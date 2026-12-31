"""Build-time only: local synthetic ELF and embedded exact fs-verity policy."""
import argparse
import ctypes
import fcntl
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import uuid


class Enable(ctypes.Structure):
    _fields_ = [('version', ctypes.c_uint32), ('algorithm', ctypes.c_uint32),
                ('block', ctypes.c_uint32), ('salt_size', ctypes.c_uint32),
                ('salt_ptr', ctypes.c_uint64), ('sig_size', ctypes.c_uint32),
                ('reserved', ctypes.c_uint32), ('sig_ptr', ctypes.c_uint64),
                ('reserved2', ctypes.c_uint64 * 11)]


class Measure(ctypes.Structure):
    _fields_ = [('algorithm', ctypes.c_uint16), ('size', ctypes.c_uint16),
                ('digest', ctypes.c_ubyte * 32)]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--out', required=True, type=Path)
    args = parser.parse_args()
    if os.environ.get('PROFILE') != 'debug':
        raise SystemExit('US5 fixture is debug-only; release is forbidden')
    out = args.out.resolve(strict=True)
    cache = Path.home() / '.cache'
    cache.mkdir(mode=0o700, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix='arp-us5-desktop-', dir=cache))
    build_id = uuid.uuid4().hex
    try:
        control = root / 'control'
        control.mkdir(mode=0o700)
        (root / 'artifacts').mkdir(mode=0o700)
        for directory in ['profile', 'profile/home', 'profile/cache', 'profile/config', 'profile/data', 'profile/state']:
            (root / directory).mkdir(mode=0o700)
        (out / 'control.h').write_text('#define CONTROL_ROOT ' + json.dumps(str(control)) + '\n')
        records = []
        source = Path(__file__).with_name('tool.c').resolve(strict=True)
        for provider, variant in [('claude', ['-DCLAUDE']), ('codex', [])]:
            binary = out / ('us5-' + provider)
            subprocess.run(['/usr/bin/cc', '-O2', '-Wall', '-Wextra', '-Werror',
                            '-I', str(out), '-DPROVIDER=' + json.dumps(provider),
                            *variant, str(source), '-o', str(binary)], check=True)
            binary.chmod(0o700)
            # Measure an anonymous disk inode; do not protect the source or mount anything.
            writer = os.open(root, os.O_TMPFILE | os.O_EXCL | os.O_RDWR, 0o600)
            try:
                with binary.open('rb') as src, os.fdopen(os.dup(writer), 'wb') as dst:
                    shutil.copyfileobj(src, dst, 1024 * 1024)
                reader = os.open('/proc/self/fd/' + str(writer), os.O_RDONLY)
            finally:
                os.close(writer)
            try:
                enable = Enable(version=1, algorithm=1, block=4096)
                fcntl.ioctl(reader, 0x40806685, bytes(enable))
                measure = bytearray(bytes(Measure(size=32)))
                fcntl.ioctl(reader, 0xc0046686, measure, True)
                measured = Measure.from_buffer_copy(measure)
                if measured.algorithm != 1 or measured.size != 32:
                    raise RuntimeError('unsupported verity parameters')
                digest = list(measured.digest)
            finally:
                os.close(reader)
            records.append((provider, binary, binary.stat().st_size, digest))
        generated = [
            'pub const MARKER: &str = "ARP_US5_DESKTOP_FIXTURE_V1";',
            'pub const ROOT: &str = ' + json.dumps(str(root)) + ';',
            'pub const BUILD_ID: &str = ' + json.dumps(build_id) + ';',
        ]
        for provider, binary, size, digest in records:
            name = provider.upper()
            generated.extend([
                f'pub const {name}_BYTES: &[u8] = include_bytes!(' + json.dumps(str(binary)) + ');',
                f'pub const {name}_SIZE: u64 = {size};',
                f'pub const {name}_DIGEST: [u8; 32] = {digest!r};',
            ])
        (out / 'us5_fixture.rs').write_text('\n'.join(generated) + '\n')
        (out / 'us5-fixture-build.json').write_text(json.dumps(dict(root=str(root), buildId=build_id)))
    except BaseException:
        shutil.rmtree(root)
        raise


if __name__ == '__main__':
    main()
