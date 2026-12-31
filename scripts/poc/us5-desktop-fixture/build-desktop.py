"""Build the dedicated offline desktop variant without replacing the normal release."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import time


def digest(path):
    with path.open('rb') as source:
        return hashlib.file_digest(source, 'sha256').hexdigest()


def main():
    repo = Path(__file__).resolve().parents[3]
    target = repo / 'src-tauri/target'
    normal = target / 'release/arp-poc'
    previous = digest(normal)
    dedicated = target / 'us5-desktop-fixture'
    dedicated.mkdir(exist_ok=True)
    command = ['npm', 'run', 'tauri', '--', 'build', '--debug', '--no-bundle',
               '--features', 'us5-desktop-fixture', '--config',
               'src-tauri/tauri.us5-fixture.conf.json', '--', '--offline', '--locked',
               '--target-dir', str(dedicated), '-j', '2']
    start = time.monotonic()
    with (dedicated / 'build.log').open('w') as log:
        result = subprocess.run(command, cwd=repo, stdout=log, stderr=subprocess.STDOUT)
    if digest(normal) != previous:
        raise RuntimeError('normal release changed during fixture build')
    if result.returncode:
        raise SystemExit('Fixture build failed. See ' + str(dedicated / 'build.log'))
    binary = dedicated / 'debug/arp-us5-fixture'
    shutil.copyfile(dedicated / 'debug/arp-poc', binary)
    binary.chmod(0o700)
    info = json.loads(subprocess.check_output([binary, '--internal-us5-fixture-info'], text=True))
    if info['marker'] != 'ARP_US5_DESKTOP_FIXTURE_V1':
        raise RuntimeError('wrong variant')
    manifest = dict(variant='us5-desktop-fixture-debug-v1', binary=str(binary),
                    binarySha256=digest(binary), root=info['root'], buildId=info['buildId'])
    (dedicated / 'manifest.json').write_text(json.dumps(manifest, indent=2) + '\n')
    report = dict(status='passed', command=command, seconds=round(time.monotonic()-start, 3),
                  normalReleaseSha256=previous, normalReleasePreserved=True, **manifest)
    (dedicated / 'build-result.json').write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps(report, indent=2))


if __name__ == '__main__':
    main()
