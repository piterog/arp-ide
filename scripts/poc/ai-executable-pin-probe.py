#!/usr/bin/env python3
"""Bounded synthetic executable identity experiments; never runs an installed AI CLI."""
import argparse
import contextlib
import errno
import fcntl
import hashlib
import json
import mmap
import os
from pathlib import Path
import select
import signal
import stat
import subprocess
import tempfile
import threading
import time

FICLONE = 0x40049409
LIMIT = 65536
EXPERIMENTAL_MAX = 384 * 1024 * 1024
CHUNK = 1024 * 1024
SEALS = fcntl.F_SEAL_WRITE | fcntl.F_SEAL_GROW | fcntl.F_SEAL_SHRINK | fcntl.F_SEAL_SEAL
SCRIPT = (b'#!/bin/sh\nif [ "$1" = "--stall" ]; then printf "ready\\n"; '
          b'exec /usr/bin/sleep 20; fi\n'
          b'if [ "$1" = "--version" ]; then printf "fixture-1\\n"; '
          b'else printf "answer-1\\n"; fi\nexit 0\n')


class Cancelled(Exception):
    pass


class LimitExceeded(Exception):
    pass


def write_fixture(path, size=None):
    size = len(SCRIPT) if size is None else size
    if not len(SCRIPT) <= size <= EXPERIMENTAL_MAX:
        raise LimitExceeded('Synthetic fixture size outside experimental bounds')
    with path.open('wb') as output:
        output.write(SCRIPT)
        left = size - len(SCRIPT)
        while left:
            data = b'#' * min(left, CHUNK)
            output.write(data)
            left -= len(data)
    path.chmod(0o700)


@contextlib.contextmanager
def captured(source, root, limit=LIMIT, cancelled=lambda: False, fail_copy=False, snapshot_info=None):
    """Proof primitive for fixture inputs, not a production path resolver or policy."""
    source_fd = clone_fd = memory_fd = None
    def checkpoint():
        if cancelled():
            raise Cancelled('Synthetic capture cancelled')
    try:
        checkpoint()
        source_fd = os.open(source, os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC | os.O_NONBLOCK)
        metadata = os.fstat(source_fd)
        if (not stat.S_ISREG(metadata.st_mode) or metadata.st_uid not in (0, os.geteuid())
                or metadata.st_mode & 0o022 or not metadata.st_mode & 0o111):
            raise PermissionError('Fixture source type, owner or permissions refused')
        clone_fd = os.open(root, os.O_TMPFILE | os.O_RDWR | os.O_CLOEXEC, 0o600)
        fcntl.ioctl(clone_fd, FICLONE, source_fd)
        snapshot_stat = os.fstat(clone_fd)
        size = snapshot_stat.st_size
        if snapshot_info is not None:
            snapshot_info.update(sourceStBlocksBytes=metadata.st_blocks*512,
                                 snapshotStBlocksBytes=snapshot_stat.st_blocks*512,
                                 snapshotLogicalBytes=size,
                                 diskMetricNote='st_blocks is allocation metadata, not exclusive physical usage; reflink extents may be shared')
        if not 0 < size <= limit or size > EXPERIMENTAL_MAX or os.fstat(clone_fd).st_nlink:
            raise LimitExceeded('Anonymous snapshot exceeded experimental limits')
        checkpoint()
        memory_fd = os.memfd_create('arp-synthetic-fixture', os.MFD_ALLOW_SEALING | os.MFD_CLOEXEC)
        offset = 0
        while offset < size:
            checkpoint()
            data = os.pread(clone_fd, min(CHUNK, size-offset), offset)
            if not data:
                raise RuntimeError('Truncated synthetic snapshot')
            if fail_copy and offset:
                raise OSError(errno.ENOSPC, 'Injected fixture copy failure')
            view = memoryview(data)
            while view:
                written = os.write(memory_fd, view)
                if written <= 0:
                    raise RuntimeError('Incomplete synthetic capture')
                view = view[written:]
            offset += len(data)
        os.fchmod(memory_fd, 0o500)
        fcntl.fcntl(memory_fd, fcntl.F_ADD_SEALS, SEALS)
        if fcntl.fcntl(memory_fd, fcntl.F_GET_SEALS) & SEALS != SEALS:
            raise RuntimeError('Missing required fixture seals')
        checkpoint()
        digest = hashlib.sha256()
        for offset in range(0, size, CHUNK):
            checkpoint()
            block = os.pread(memory_fd, min(CHUNK, size-offset), offset)
            if len(block) != min(CHUNK, size-offset):
                raise RuntimeError('Incomplete sealed fixture read')
            digest.update(block)
        os.close(source_fd); source_fd = None
        os.close(clone_fd); clone_fd = None
        yield memory_fd, size, digest.hexdigest()
    finally:
        for descriptor in (memory_fd, clone_fd, source_fd):
            if descriptor is not None:
                os.close(descriptor)


def output(fd, root, *args):
    return subprocess.run([f'/proc/self/fd/{fd}', *args], pass_fds=(fd,), cwd=root,
                          env={'PATH': '/usr/bin:/bin', 'HOME': str(root), 'LANG': 'C.UTF-8'},
                          check=True, capture_output=True, timeout=5).stdout


def expect_failure(action, expected, number=None):
    try:
        action()
    except expected as error:
        if number is not None and error.errno != number:
            raise
    else:
        raise AssertionError('Expected fixture failure did not occur')


def descriptor_count():
    return len(list(Path('/proc/self/fd').iterdir()))


def stalled_child(fd, root, label):
    child = subprocess.Popen([f'/proc/self/fd/{fd}', '--stall'], pass_fds=(fd,), cwd=root,
                             env={'PATH': '/usr/bin:/bin', 'HOME': str(root)},
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
    try:
        if not select.select([child.stdout], [], [], 3)[0] or child.stdout.readline() != b'ready\n':
            raise RuntimeError('Synthetic child failed to become ready')
        if label == 'timeout-child':
            try:
                child.wait(timeout=0.05)
            except subprocess.TimeoutExpired:
                pass
            else:
                raise AssertionError('Stalled child unexpectedly exited')
    finally:
        if child.poll() is None:
            os.killpg(child.pid, signal.SIGTERM)
        try:
            child.communicate(timeout=2)
        except subprocess.TimeoutExpired:
            os.killpg(child.pid, signal.SIGKILL)
            child.communicate(timeout=2)
        try:
            os.killpg(child.pid, 0)
        except ProcessLookupError:
            pass
        else:
            raise RuntimeError('Synthetic child process group remained')
    return {'childReaped': True, 'trigger': label}


def suite(root):
    results = []
    def case(name, action):
        before = descriptor_count()
        value = action() or {}
        if descriptor_count() != before:
            raise RuntimeError(f'Descriptors remained after {name}')
        results.append({'case': name, 'passed': True, 'descriptorsReleased': True, **value})

    source = root / 'synthetic-tool'
    def preserved(kind):
        target = source
        if kind == 'replace-parent':
            parent = root / 'parent'; parent.mkdir()
            target = parent / 'tool'
        write_fixture(target)
        with captured(target, root) as (fd, size, digest):
            assert output(fd, root, '--version') == b'fixture-1\n'
            if kind == 'replace-path':
                replacement = root / 'replacement'
                replacement.write_bytes(SCRIPT.replace(b'answer-1', b'answer-2'))
                replacement.chmod(0o700); os.replace(replacement, source)
            elif kind == 'unlink-source':
                source.unlink()
            elif kind == 'write-in-place':
                source.write_bytes(SCRIPT.replace(b'answer-1', b'answer-2'))
            elif kind == 'replace-parent':
                parent.rename(root / 'old-parent'); parent.mkdir()
                write_fixture(parent / 'tool')
                (parent / 'tool').write_bytes(SCRIPT.replace(b'answer-1', b'answer-2'))
            assert output(fd, root) == b'answer-1\n'
            assert hashlib.sha256(os.pread(fd, size, 0)).hexdigest() == digest
        return {'sameCapturedBytes': True}
    for name in ('version-and-generation', 'replace-path', 'unlink-source', 'write-in-place', 'replace-parent'):
        case(name, lambda name=name: preserved(name))

    def seal_mutations():
        write_fixture(source)
        with captured(source, root) as (fd, size, _digest):
            for action in (lambda: os.pwrite(fd, b'x', 0), lambda: os.ftruncate(fd, 0),
                           lambda: os.ftruncate(fd, size+1),
                           lambda: fcntl.fcntl(fd, fcntl.F_ADD_SEALS, 0x10)):
                expect_failure(action, OSError, errno.EPERM)
            os.fchmod(fd, 0o700)
            with contextlib.closing(os.fdopen(os.open(f'/proc/self/fd/{fd}', os.O_WRONLY | os.O_CLOEXEC), 'wb')) as writable:
                expect_failure(lambda: os.pwrite(writable.fileno(), b'x', 0), OSError, errno.EPERM)
            assert output(fd, root) == b'answer-1\n'
    case('sealed-write-truncate-permissions', seal_mutations)

    def concurrent_source():
        a, b = b'A' * 4096, b'B' * 4096
        source.write_bytes(a); source.chmod(0o700)
        stop = threading.Event(); writes = [0]; failures = []
        def writer():
            try:
                fd = os.open(source, os.O_RDWR | os.O_CLOEXEC)
                try:
                    while not stop.is_set():
                        assert os.pwrite(fd, a if writes[0] % 2 else b, 0) == len(a)
                        writes[0] += 1
                finally:
                    os.close(fd)
            except Exception as error:
                failures.append(type(error).__name__)
        thread = threading.Thread(target=writer);thread.start()
        try:
            for _ in range(30):
                with captured(source, root) as (fd, size, _):
                    assert size == len(a) and os.pread(fd, size, 0) in (a,b)
        finally:
            stop.set();thread.join(timeout=3)
        assert not thread.is_alive() and not failures and writes[0] > 1
        return {'snapshots': 30, 'concurrentWrites': writes[0], 'claim': 'finite observation only'}
    case('concurrent-source-writes', concurrent_source)

    def same_version():
        write_fixture(source)
        with captured(source, root) as (first, _size, approved):
            assert output(first, root, '--version') == b'fixture-1\n'
            source.write_bytes(SCRIPT.replace(b'answer-1', b'answer-2'))
            with captured(source, root) as (other, _size, other_digest):
                assert output(other, root, '--version') == b'fixture-1\n'
                assert approved != other_digest
                assert other_digest not in {approved}
        return {'sameVersionDifferentIdentity': True, 'unapprovedGenerationInvocations': 0,
                'scope': 'synthetic digest comparison, not production policy implementation'}
    case('same-version-different-artifact', same_version)

    def refused(name):
        write_fixture(source)
        target = source
        if name == 'symlink':
            target=root/'link';target.symlink_to(source)
        elif name == 'group-writable':
            source.chmod(0o770)
        elif name == 'directory':
            target=root/'directory';target.mkdir()
        elif name == 'fifo':
            target=root/'fifo';os.mkfifo(target)
        def attempt():
            with captured(target, root):
                raise AssertionError('Unsafe synthetic source accepted')
        expect_failure(attempt, OSError, errno.ELOOP if name == 'symlink' else None)
    for name in ('symlink','group-writable','directory','fifo'):
        case('refuse-'+name,lambda name=name:refused(name))

    def refuse_size():
        write_fixture(source, LIMIT+1)
        def action():
            with captured(source, root): pass
        expect_failure(action, LimitExceeded)
    case('size-limit',refuse_size)

    def cancel_capture(during):
        write_fixture(source,16*CHUNK if during else None)
        calls=[0]
        def cancelled():
            calls[0]+=1
            return calls[0] >= (4 if during else 1)
        def action():
            with captured(source, root,limit=16*CHUNK,cancelled=cancelled): pass
        expect_failure(action, Cancelled)
    case('cancel-before-capture',lambda:cancel_capture(False))
    case('cancel-during-copy',lambda:cancel_capture(True))

    def copy_failure():
        write_fixture(source,2*CHUNK)
        def action():
            with captured(source,root,limit=2*CHUNK,fail_copy=True):pass
        expect_failure(action,OSError,errno.ENOSPC)
        return {'fault': 'injected ENOSPC, not a real full filesystem'}
    case('partial-copy-failure',copy_failure)
    for label in ('cancel-child','timeout-child'):
        def child_case(label=label):
            write_fixture(source)
            with captured(source,root) as (fd,_,_):return stalled_child(fd,root,label)
        case(label,child_case)
    return results


def memory_worker(root, size, mapped):
    source=root/'synthetic-large-tool';write_fixture(source,size)
    started=time.monotonic()
    snapshot_info = {}
    with captured(source,root,limit=EXPERIMENTAL_MAX,snapshot_info=snapshot_info) as (fd,actual,digest):
        capture_ms=(time.monotonic()-started)*1000
        mapping=None
        try:
            if mapped:
                mapping=mmap.mmap(fd,actual,access=mmap.ACCESS_READ)
                checksum=sum(mapping[index] for index in range(0,actual,4096))
                assert checksum>=0
            assert output(fd,root,'--version')==b'fixture-1\n'
            assert output(fd,root)==b'answer-1\n'
            print(json.dumps({'ready':True,'artifactBytes':actual,'captureMs':round(capture_ms,3),
                              'mappedAndTouchedForMeasurement':mapped,'digest':digest,
                              'descriptorsWhileHeld':descriptor_count(),'memfdStBlocksBytes':os.fstat(fd).st_blocks*512,**snapshot_info,'backingStorage':'memfd RAM/swap, even when unmapped'}),flush=True)
            # Keeps the already prepared fixture observable without a fixed sleep budget.
            select.select([0],[],[],10)
        finally:
            if mapping is not None:mapping.close()


def main():
    if not __debug__:
        raise SystemExit('Synthetic assertions require Python without -O')
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--directory',type=Path,required=True)
    parser.add_argument('--suite',action='store_true')
    parser.add_argument('--json',action='store_true')
    parser.add_argument('--expect-unsupported',action='store_true')
    parser.add_argument('--memory-bytes',type=int)
    parser.add_argument('--map-for-measurement',action='store_true')
    args=parser.parse_args()
    if not args.directory.is_dir():parser.error('--directory must be an existing directory')
    if args.memory_bytes is not None and not len(SCRIPT)<=args.memory_bytes<=EXPERIMENTAL_MAX:
        parser.error('memory fixture exceeds the experimental 384 MiB bound')
    if args.expect_unsupported and (args.suite or args.memory_bytes is not None):
        parser.error('unsupported check must be run separately')
    before=descriptor_count()
    temporary=None
    with tempfile.TemporaryDirectory(prefix='arp-ai-pin-probe-',dir=args.directory) as temporary:
        root=Path(temporary);root.chmod(0o700)
        if args.memory_bytes is not None:
            memory_worker(root,args.memory_bytes,args.map_for_measurement)
        elif args.expect_unsupported:
            write_fixture(root/'tool')
            def attempt():
                with captured(root/'tool',root):pass
            expect_failure(attempt,OSError,errno.EOPNOTSUPP)
            print(json.dumps({'unsupportedRefused':True,'errno':'EOPNOTSUPP','fallbackUsed':False}))
        else:
            results=suite(root) if args.suite else []
            if not args.suite:
                write_fixture(root/'tool')
                with captured(root/'tool',root) as (fd,_,_):
                    assert output(fd,root,'--version')==b'fixture-1\n' and output(fd,root)==b'answer-1\n'
                results=[{'case':'version-and-generation','passed':True}]
            result={'syntheticOnly':True,'results':results,'casesPassed':len(results)}
            print(json.dumps(result) if args.json else f'{len(results)} synthetic identity cases passed; no AI CLI executed.')
    assert temporary is not None and not Path(temporary).exists()
    assert descriptor_count()==before,'Descriptors remained at fixture exit'


if __name__=='__main__':
    main()
