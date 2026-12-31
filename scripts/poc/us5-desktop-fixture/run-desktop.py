"""Run the approved offline fixture on a private D-Bus session (no outer namespace)."""
import argparse
import hashlib
import json
import os
import re
from pathlib import Path
import shutil
import subprocess
import tempfile
import time


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--normal', action='store_true')
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[3]
    manifest = repo / 'src-tauri/target/us5-desktop-fixture/manifest.json'
    fixture = None if args.normal else json.loads(manifest.read_text())
    root = Path(fixture['root']) if fixture else None
    prefix = 'normal-' if args.normal else ''
    evidence = repo / 'docs/evidence/assets/us5-desktop'
    evidence.mkdir(exist_ok=True)
    bases = [Path(tempfile.mkdtemp(prefix='arp-poc-validation-')) for _ in range(2)]
    env = dict(os.environ, GTK_USE_PORTAL='1', GDK_BACKEND='x11')
    git_env = dict(env, PATH='/usr/bin:/bin', GIT_CONFIG_GLOBAL='/dev/null', GIT_CONFIG_NOSYSTEM='1')
    portal = None
    errors = []
    started = time.monotonic()
    result_code = 1
    cases = []
    desktop_tests = {}
    normal = repo / 'src-tauri/target/release/arp-poc'
    with normal.open('rb') as file:
        normal_hash = hashlib.file_digest(file, 'sha256').hexdigest()
    try:
        for base in bases:
            worktree = base / 'repo'
            (worktree / 'src').mkdir(parents=True)
            def git(*args):
                subprocess.run(['/usr/bin/git', *args], cwd=worktree, env=git_env, check=True, capture_output=True)
            git('init', '-b', 'main')
            git('config', 'user.name', 'ArP Offline Demo')
            git('config', 'user.email', 'demo@arp.invalid')
            (worktree / 'src/change.php').write_text('<?php\n// baseline\n')
            git('add', '--', 'src/change.php')
            git('commit', '-m', 'demo: baseline')
            (worktree / 'src/change.php').write_text('<?php\n// staged synthetic change\n')
            git('add', '--', 'src/change.php')
        session = bases[0] / 'session.json'
        session.write_text(json.dumps(dict(base=str(bases[0]), repo=str(bases[0] / 'repo'))))
        env.update(ARP_DESKTOP_SESSION=str(session))
        env.pop('ARP_US5_DESKTOP_MANIFEST', None)
        if fixture:
            env['ARP_US5_DESKTOP_MANIFEST'] = str(manifest)
        # This script is itself run under dbus-run-session; wait for ownership before app startup.
        paths = [bases[0]/'repo', bases[0]/'repo', bases[1]/'repo', bases[0]/'repo', bases[1]/'repo']
        portal = subprocess.Popen(['/usr/bin/python3', 'scripts/poc/test-file-portal.py', *map(str, paths)],
                                  cwd=repo, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        line = portal.stdout.readline()
        if 'Portal de teste pronto' not in line:
            raise RuntimeError('private portal did not acquire its name: ' + line)
        command = ['npx', '--no-install', 'wdio', 'run', 'tests/desktop/wdio.conf.ts', '--spec', 'tests/desktop/ai-stale.spec.ts']
        with (evidence / (prefix + 'desktop.log')).open('w') as log:
            result = subprocess.run(command, cwd=repo, env=env, stdout=log, stderr=subprocess.STDOUT, timeout=600)
        result_code = result.returncode
        log_text = (evidence / (prefix + 'desktop.log')).read_text()
        passing = re.search(r'(\d+) passing \(', log_text)
        skipped = re.search(r'(\d+) skipped', log_text)
        desktop_tests = dict(passed=int(passing[1]) if passing else 0, skipped=int(skipped[1]) if skipped else 0)
        if result_code == 0 and desktop_tests['passed'] != (1 if args.normal else 2):
            errors.append('expected desktop tests did not execute')
        cases_file = bases[0] / 'ipc-cases.json'
        if cases_file.exists():
            cases = json.loads(cases_file.read_text())
        if result_code == 0 and fixture and len(cases) != 32:
            errors.append('expected IPC matrix did not complete')
        for image in bases[0].glob('*.png'):
            shutil.copyfile(image, evidence / image.name)
    except Exception as error:
        errors.append(str(error))
    finally:
        if portal:
            portal.terminate()
            try:
                portal.wait(timeout=3)
            except subprocess.TimeoutExpired:
                portal.kill(); portal.wait(timeout=3)
                errors.append('portal required forced termination')
        for provider in (['claude', 'codex'] if root else []):
            pid_file = root / 'control' / (provider + '-started')
            if pid_file.exists():
                pid = int(pid_file.read_text().strip())
                if Path('/proc', str(pid)).exists():
                    errors.append(provider + ' process still exists after session')
        if not errors:
            for base in bases:
                shutil.rmtree(base)
            for file in ((root / 'control').iterdir() if root else []):
                if file.is_file() and not file.is_symlink():
                    file.unlink()
        with normal.open('rb') as file:
            unchanged = hashlib.file_digest(file, 'sha256').hexdigest() == normal_hash
        report = dict(status='passed' if result_code == 0 and not errors and unchanged else 'failed',
                      exitCode=result_code, desktopTests=desktop_tests, cases=cases, passedCases=len(cases), cleanupErrors=errors,
                      cleaned=not errors, realCliExecuted=False, normalReleasePreserved=unchanged,
                      normalReleaseSha256=normal_hash, fixtureBinarySha256=fixture['binarySha256'] if fixture else None,
                      seconds=round(time.monotonic()-started, 3))
        (evidence / (prefix + 'desktop-result.json')).write_text(json.dumps(report, indent=2)+'\n')
        print(json.dumps(report, indent=2))
    raise SystemExit(0 if report['status'] == 'passed' else 1)


if __name__ == '__main__':
    main()
