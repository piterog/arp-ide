#!/usr/bin/env python3
"""Synthetic fs-verity proof on a fresh ext4 image only; no sudo.

Never enables verity on the host filesystem. UDisks may refuse setup; that is
reported as blocked, not as a successful integrity or resource experiment.
Only --interactive-setup lets the user's terminal request local authorization.
"""
import argparse
import errno
import fcntl
import hashlib
import json
import mmap
import os
from pathlib import Path
import re
import resource
import shutil
import select
import signal
import stat
import struct
import subprocess
import tempfile
import time

ENABLE = 0x40806685
MEASURE = 0xc0046686
IMAGE_BYTES = 64 * 1024 * 1024
EXTENDED_IMAGE_BYTES = 512 * 1024 * 1024
MAX_FILE_BYTES = 384 * 1024 * 1024
BLOCK_BYTES = 4096
SOURCE = r'''#include <stdio.h>
#include <string.h>
#include <unistd.h>
int main(int argc, char **argv) {
  if (argc > 1 && !strcmp(argv[1], "--stall")) {
    puts("ready"); fflush(stdout); for (;;) pause();
  }
  puts(argc > 1 && !strcmp(argv[1], "--version") ? "fixture-1" : "answer-1");
  return 0;
}
'''


class Blocked(Exception):
    pass


def run(argv, *, data=None, timeout=15, interactive=False):
    result = subprocess.run(argv, input=data, text=True, stdout=subprocess.PIPE,
                            stderr=None if interactive else subprocess.PIPE,
                            timeout=timeout, check=False)
    if result.returncode:
        raise Blocked(json.dumps(dict(command=argv, exitCode=result.returncode,
                                      stderr=(result.stderr or 'See terminal')[-4096:]), ensure_ascii=False))
    return result.stdout.strip()


def measure(fd):
    value = bytearray(struct.pack('HH', 1, 64) + bytes(64))
    fcntl.ioctl(fd, MEASURE, value, True)
    algorithm, length = struct.unpack_from('HH', value)
    if algorithm != 1 or length != 32:
        raise RuntimeError('Unexpected fs-verity digest format')
    return bytes(value[4:4 + length]).hex()


def enable_argument():
    return struct.pack('=IIIIQIIQ11Q', 1, 1, BLOCK_BYTES, 0, 0, 0, 0, 0, *([0] * 11))


def format_image(image):
    run(['mkfs.ext4', '-q', '-b', str(BLOCK_BYTES), '-O', 'verity', '-E',
         f'root_owner={os.getuid()}:{os.getgid()}', str(image)])


def protect(path, *, limit=MAX_FILE_BYTES, cancelled=lambda: False):
    if cancelled():
        raise InterruptedError('Cancelled before opening synthetic fixture')
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC | os.O_NONBLOCK)
    try:
        metadata = os.fstat(fd)
        if (not stat.S_ISREG(metadata.st_mode) or metadata.st_uid != os.getuid()
                or metadata.st_mode & 0o022 or not metadata.st_mode & 0o111):
            raise PermissionError('Unsafe synthetic fixture type, owner or mode')
        if not 0 < metadata.st_size <= min(limit, MAX_FILE_BYTES):
            raise ValueError('Synthetic fixture exceeds size budget')
        if cancelled():
            raise InterruptedError('Cancelled before enabling verity')
        fcntl.ioctl(fd, ENABLE, enable_argument())
        return fd, measure(fd)
    except BaseException:
        os.close(fd)
        raise


def exercise(root, report, extended=False):
    """Called only after verifying the loop backing file and exact mount."""
    cases = report['cases']
    descriptors_before = len(os.listdir('/proc/self/fd'))
    report['stage'] = 'check-filesystem-block-size'
    block_size = os.statvfs(root).f_frsize
    if block_size != BLOCK_BYTES:
        raise RuntimeError(f'Filesystem block size {block_size}; expected {BLOCK_BYTES}')
    report['filesystemBlockBytes'] = block_size
    report['stage'] = 'compile-original-fixture'
    path = root / 'fixture'
    run(['/usr/bin/cc', '-O2', '-x', 'c', '-', '-o', str(path)], data=SOURCE)
    path.chmod(0o700)
    report['stage'] = 'measure-unprotected-file'
    with path.open('rb') as source:
        try:
            measure(source.fileno())
        except OSError as error:
            if error.errno != errno.ENODATA:
                raise
            cases.append('unprotected-file-refused')
        else:
            raise RuntimeError('Unprotected file unexpectedly has verity')
    report['stage'] = 'enable-and-measure-original'
    fd, digest = protect(path)
    try:
        def execute(argument):
            result = subprocess.run([f'/proc/self/fd/{fd}', argument], pass_fds=(fd,),
                                    capture_output=True, text=True, timeout=5, check=True)
            return result.stdout.strip()

        report['stage'] = 'version-and-generation-same-descriptor'
        if execute('--version') != 'fixture-1' or execute('--draft') != 'answer-1':
            raise RuntimeError('Fixture execution mismatch')
        cases.append('version-and-generation-same-descriptor')
        for label, flags in [('write-refused', os.O_WRONLY),
                             ('truncate-refused', os.O_WRONLY | os.O_TRUNC)]:
            report['stage'] = label
            try:
                writer = os.open(path, flags)
            except OSError as error:
                if error.errno not in (errno.EPERM, errno.EACCES):
                    raise
                cases.append(label)
            else:
                os.close(writer)
                raise RuntimeError(label + ' failed')
        report['stage'] = 'chmod-does-not-remove-verity'
        path.chmod(0o700)
        try:
            os.truncate(path, 0)
        except OSError as error:
            if error.errno != errno.EPERM:
                raise
            cases.append('chmod-does-not-remove-verity')
        else:
            raise RuntimeError('chmod allowed mutation')
        report['stage'] = 'same-version-different-identity'
        replacement = root / 'replacement'
        run(['/usr/bin/cc', '-O2', '-x', 'c', '-', '-o', str(replacement)],
            data=SOURCE.replace('answer-1', 'answer-2'))
        second_fd, second_digest = protect(replacement)
        try:
            if second_digest == digest:
                raise RuntimeError('Different fixture bytes have identical identity')
            cases.append('same-version-different-identity')
        finally:
            os.close(second_fd)
        report['stage'] = 'pathname-replacement-preserves-original'
        os.replace(replacement, path)
        if execute('--draft') != 'answer-1' or measure(fd) != digest:
            raise RuntimeError('Replacement changed preserved identity')
        cases.append('pathname-replacement-preserves-original')
        report['stage'] = 'unlink-preserves-original'
        path.unlink()
        if execute('--draft') != 'answer-1':
            raise RuntimeError('Unlink changed preserved executable')
        cases.append('unlink-preserves-original')
        if extended:
            for label in ('cancel-child', 'timeout-child'):
                report['stage'] = label
                stalled_child(fd, label)
                cases.append(label)
    finally:
        os.close(fd)
    if extended:
        report['stage'] = 'extended-input-refusals'
        input_refusals(root, cases)
        report['stage'] = 'open-writer-prevents-enable'
        writer_path = root / 'writer-fixture'
        writer_path.write_bytes(b'fixture'); writer_path.chmod(0o700)
        writer = os.open(writer_path, os.O_WRONLY)
        try:
            expect_refusal(lambda: protect(writer_path), OSError, errno.ETXTBSY)
        finally:
            os.close(writer)
        cases.append('open-writer-prevents-enable')
        writer_path.unlink()
        report['stage'] = 'parent-replacement-preserves-original'
        parent = root / 'parent'
        parent.mkdir()
        tool = parent / 'fixture'
        run(['/usr/bin/cc', '-O2', '-x', 'c', '-', '-o', str(tool)], data=SOURCE)
        tool.chmod(0o700)
        parent_fd, parent_digest = protect(tool)
        try:
            parent.rename(root / 'old-parent')
            parent.mkdir()
            (parent / 'fixture').write_bytes(b'replacement')
            result = subprocess.run([f'/proc/self/fd/{parent_fd}', '--draft'],
                                    pass_fds=(parent_fd,), capture_output=True, text=True,
                                    timeout=5, check=True)
            if result.stdout.strip() != 'answer-1' or measure(parent_fd) != parent_digest:
                raise RuntimeError('Parent replacement changed preserved executable')
        finally:
            os.close(parent_fd)
        cases.append('parent-replacement-preserves-original')
        if len(os.listdir('/proc/self/fd')) != descriptors_before:
            raise RuntimeError('Extended suite leaked descriptors')
        cases.append('descriptors-released')
    return dict(cases=cases, passed=len(cases), originalDigest=digest,
                limitations=['No real AI CLI executed or qualified',
                             'No production policy, resolver or permit implemented',
                             'Trusted OS loader/libraries; mutable bundles not covered',
                             'No corruption injection or resource benchmark in this suite',
                             'No cancellation/timeout guarantee for ENABLE ioctl proved'])


def expect_refusal(action, expected, number=None):
    before = len(os.listdir('/proc/self/fd'))
    try:
        result = action()
    except expected as error:
        if number is not None and error.errno != number:
            raise
    else:
        if isinstance(result, tuple):
            os.close(result[0])
        raise RuntimeError('Unsafe fixture unexpectedly accepted')
    if len(os.listdir('/proc/self/fd')) != before:
        raise RuntimeError('Refusal leaked descriptors')


def input_refusals(root, cases):
    source = root / 'input-fixture'
    source.write_bytes(b'fixture'); source.chmod(0o700)
    link = root / 'input-link'; link.symlink_to(source)
    directory = root / 'input-directory'; directory.mkdir()
    fifo = root / 'input-fifo'; os.mkfifo(fifo)
    for label, path, expected, number in (
            ('symlink-refused', link, OSError, errno.ELOOP),
            ('directory-refused', directory, PermissionError, None),
            ('fifo-refused-without-blocking', fifo, PermissionError, None)):
        expect_refusal(lambda: protect(path), expected, number)
        cases.append(label)
    source.chmod(0o720)
    expect_refusal(lambda: protect(source), PermissionError)
    cases.append('group-writable-refused')
    source.chmod(0o700)
    expect_refusal(lambda: protect(source, limit=1), ValueError)
    cases.append('size-budget-refused')
    expect_refusal(lambda: protect(source, cancelled=lambda: True), InterruptedError)
    cases.append('cancel-before-open')
    states = iter((False, True))
    expect_refusal(lambda: protect(source, cancelled=lambda: next(states)), InterruptedError)
    cases.append('cancel-before-enable')
    source.unlink(); link.unlink(); fifo.unlink(); directory.rmdir()


def stalled_child(fd, label):
    child = subprocess.Popen([f'/proc/self/fd/{fd}', '--stall'], pass_fds=(fd,),
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                             start_new_session=True)
    try:
        if not select.select([child.stdout], [], [], 3)[0] or child.stdout.readline() != b'ready\n':
            raise RuntimeError('Synthetic child did not become ready')
        if label == 'timeout-child':
            try:
                child.wait(timeout=0.05)
            except subprocess.TimeoutExpired:
                pass
            else:
                raise RuntimeError('Synthetic stalled child unexpectedly exited')
    finally:
        if child.poll() is None:
            os.killpg(child.pid, signal.SIGTERM)
        try:
            child.communicate(timeout=2)
        except subprocess.TimeoutExpired:
            os.killpg(child.pid, signal.SIGKILL)
            child.communicate(timeout=3)
    try:
        os.killpg(child.pid, 0)
    except ProcessLookupError:
        return
    raise RuntimeError('Synthetic process group remains after collection')


def memory_sample():
    fields = {}
    for line in Path('/proc/self/smaps_rollup').read_text().splitlines():
        if ':' in line:
            key, value = line.split(':', 1)
            if key in ('Rss', 'Pss', 'Pss_Anon', 'Pss_File', 'Pss_Shmem'):
                fields[key + 'Bytes'] = int(value.split()[0]) * 1024
    if 'PssBytes' not in fields or 'RssBytes' not in fields:
        raise RuntimeError('Required RSS/PSS metrics unavailable')
    fields['descriptorCount'] = len(os.listdir('/proc/self/fd'))
    return fields


def resource_trials(root, report):
    """Paired process samples, not a total-system/kernel/real-CLI benchmark."""
    path = root / 'resource-fixture'
    run(['/usr/bin/cc', '-O2', '-x', 'c', '-', '-o', str(path)], data=SOURCE)
    native = path.read_bytes(); path.unlink()
    report['resourceTrials'] = []
    for size in (64 * 1024, 16 * 1024 * 1024, 320 * 1024 * 1024):
        for repetition in range(1, 4):
            report['stage'] = f'resources-{size}-{repetition}'
            with path.open('xb') as output:
                output.write(native)
                remaining = size - len(native)
                while remaining:
                    chunk = b'#' * min(remaining, 1024 * 1024)
                    output.write(chunk); remaining -= len(chunk)
                output.flush(); os.fsync(output.fileno())
            path.chmod(0o700)
            sample = dict(sizeBytes=size, repetition=repetition, before=memory_sample())
            started = time.monotonic()
            fd, digest = protect(path)
            try:
                sample['enableAndMeasureMs'] = round((time.monotonic() - started) * 1000, 3)
                sample['afterEnable'] = memory_sample()
                sample['fileAllocatedBytes'] = os.fstat(fd).st_blocks * 512
                sample['verityDigest'] = digest
                for arg, expected in (('--version', 'fixture-1'), ('--draft', 'answer-1')):
                    result = subprocess.run([f'/proc/self/fd/{fd}', arg], pass_fds=(fd,),
                                            capture_output=True, text=True, timeout=5, check=True)
                    if result.stdout.strip() != expected:
                        raise RuntimeError('Resource fixture output mismatch')
                with mmap.mmap(fd, 0, access=mmap.ACCESS_READ) as mapping:
                    sample['touchChecksum'] = sum(mapping[offset] for offset in range(0, size, BLOCK_BYTES))
                    sample['mappedAndTouched'] = memory_sample()
                sample['afterUnmap'] = memory_sample()
                # Cache eviction is only a hint. No drop_caches or global setting.
                os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
            finally:
                os.close(fd)
                path.unlink()
            sample['afterRelease'] = memory_sample()
            report['resourceTrials'].append(sample)
    report['resourceNotes'] = [
        'Nine paired trials in one Python supervisor; not isolated CLI RSS or total system RAM',
        'No memfd image; page cache and verity kernel metadata not accounted by process PSS alone',
        'Loop image may add host cache; cache state uncontrolled and eviction is only a hint',
        'Mapping/touch intentionally faults all file pages; memory can rise with file size',
        'st_blocks is allocation metadata, not exclusive physical storage',
        'Preparation cancellation checkpoints do not prove interruption inside ENABLE',
        'No real AI CLI, production resolver, approved artifact policy or runtime qualification']


def backing_matches(device, image):
    path = Path('/sys/class/block') / Path(device).name / 'loop/backing_file'
    try:
        return path.read_text().strip().removesuffix(' (deleted)') == str(image)
    except FileNotFoundError:
        return False


def unmount_verified_loop(device, image):
    if not backing_matches(device, image):
        return
    run(['udisksctl', 'unmount', '--block-device', device, '--no-user-interaction'])
    state = subprocess.run(['findmnt', '--source', device], capture_output=True, text=True,
                           timeout=5, check=False)
    if state.returncode not in (0, 1):
        raise RuntimeError('Cannot verify unmount: ' + state.stderr[-1024:])
    if state.returncode == 0 and backing_matches(device, image):
        raise RuntimeError('Disposable image remains mounted after successful unmount command')


def delete_verified_loop(device, image):
    if not backing_matches(device, image):
        return
    run(['udisksctl', 'loop-delete', '--block-device', device, '--no-user-interaction'])
    # Loop detach may only set autoclear. Command success is not proof of release.
    for _ in range(20):
        if not backing_matches(device, image):
            return
        time.sleep(0.05)
    raise RuntimeError('Disposable backing remains attached after loop-delete; preserve image')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--directory', type=Path, required=True,
                        help='Existing directory for a NEW disposable 64 MiB image')
    parser.add_argument('--interactive-setup', action='store_true',
                        help='User terminal only: allow UDisks to request local authorization')
    parser.add_argument('--extended', action='store_true',
                        help='512 MiB disposable image, adversarial suite and nine resource trials')
    options = parser.parse_args()
    if options.interactive_setup and not os.isatty(0):
        parser.error('--interactive-setup requires the user controlling a terminal')
    authorization = [] if options.interactive_setup else ['--no-user-interaction']
    image_bytes = EXTENDED_IMAGE_BYTES if options.extended else IMAGE_BYTES
    report = dict(status='blocked', productionChanged=False, realCliExecuted=False,
                  imageBytes=image_bytes, blockBytes=BLOCK_BYTES, cases=[], passed=0,
                  stage='preflight', cleanupErrors=[])
    required = ('mkfs.ext4', 'udisksctl', 'findmnt', 'cc')
    missing = [name for name in required if not shutil.which(name)]
    if missing:
        report['reason'] = 'Missing existing tools: ' + ', '.join(missing)
        print(json.dumps(report, indent=2))
        return 2
    root = Path(tempfile.mkdtemp(prefix='arp-ai-verity-', dir=options.directory.resolve()))
    image = root / 'disposable.ext4'
    device = mounted = None
    started = time.monotonic()
    try:
        if options.extended:
            limits = ((resource.RLIMIT_AS, 1536 * 1024 * 1024),
                      (resource.RLIMIT_FSIZE, EXTENDED_IMAGE_BYTES),
                      (resource.RLIMIT_NOFILE, 128), (resource.RLIMIT_CPU, 45))
            for kind, ceiling in limits:
                existing = resource.getrlimit(kind)
                value = min([ceiling] + [n for n in existing if n != resource.RLIM_INFINITY])
                resource.setrlimit(kind, (value, value))
            report['limits'] = dict(addressSpaceBytes=1536 * 1024 * 1024,
                                  fileSizeBytes=EXTENDED_IMAGE_BYTES,
                                  descriptors=128, cpuSeconds=45,
                                  note='Upper ceilings; inherited lower limits are preserved')
        report['stage'] = 'create-image'
        with image.open('xb') as output:
            output.truncate(image_bytes)
        image.chmod(0o600)
        report['stage'] = 'format-image'
        format_image(image)
        report['stage'] = 'loop-setup'
        try:
            output = run(['udisksctl', 'loop-setup', '--file', str(image),
                          '--no-partition-scan', *authorization],
                         timeout=60 if options.interactive_setup else 15,
                         interactive=options.interactive_setup)
        except subprocess.TimeoutExpired:
            report['cleanupErrors'].append('Loop setup timed out; preserve image for inspection')
            raise
        match = re.search(r'(/dev/loop[0-9]+)', output)
        if not match:
            # Preserve backing image rather than delete a possibly attached file.
            report['cleanupErrors'].append('Loop setup returned no recognizable device; inspect UDisks')
            raise RuntimeError('Cannot identify the new loop device: ' + output)
        candidate = match.group(1)
        backing = Path('/sys/class/block') / Path(candidate).name / 'loop/backing_file'
        if Path(backing.read_text().strip()).resolve() != image:
            report['cleanupErrors'].append('Unverified device; no unmount/delete attempted')
            raise RuntimeError('Loop backing file does not match private image')
        device = candidate
        report['stage'] = 'mount-image'
        run(['udisksctl', 'mount', '--block-device', device, *authorization],
            timeout=60 if options.interactive_setup else 15,
            interactive=options.interactive_setup)
        mounted = device
        report['stage'] = 'verify-mount'
        info = json.loads(run(['findmnt', '--json', '--source', device,
                               '--output', 'SOURCE,FSTYPE,TARGET']))['filesystems']
        if len(info) != 1 or info[0]['source'] != device or info[0]['fstype'] != 'ext4':
            raise RuntimeError('Cannot verify exact disposable ext4 mount')
        mount_root = Path(info[0]['target'])
        report.update(exercise(mount_root, report, options.extended))
        if options.extended:
            resource_trials(mount_root, report)
            report['limitations'] = report['resourceNotes'] + ['No corruption injection performed']
        report['status'] = 'passed'
        report['stage'] = 'complete'
    except Blocked as error:
        report['reason'] = str(error)
    except Exception as error:
        report['status'] = 'failed'
        report['reason'] = type(error).__name__ + ': ' + str(error)
        if isinstance(error, OSError):
            report['errno'] = error.errno
    finally:
        report['passed'] = len(report['cases'])
        if mounted:
            try:
                unmount_verified_loop(device, image)
                mounted = None
            except Exception as error:
                report['cleanupErrors'].append(str(error))
        if device and not mounted:
            try:
                delete_verified_loop(device, image)
                device = None
            except Exception as error:
                report['cleanupErrors'].append(str(error))
        if not report['cleanupErrors'] and not device:
            try:
                shutil.rmtree(root)
            except OSError as error:
                report['cleanupErrors'].append(str(error))
        if report['cleanupErrors'] or device:
            report['preservedDirectory'] = str(root)
            if report['status'] == 'passed':
                report['status'] = 'failed'
                report['reason'] = 'Integrity cases passed but cleanup was not confirmed'
        report['elapsedSeconds'] = round(time.monotonic() - started, 3)
        report['cleaned'] = not root.exists()
        report['probeSha256'] = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    print(json.dumps(report, indent=2, ensure_ascii=False))
    return 0 if report['status'] == 'passed' and report['cleaned'] else 2


if __name__ == '__main__':
    raise SystemExit(main())
