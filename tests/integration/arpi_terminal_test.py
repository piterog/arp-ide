#!/usr/bin/env python3
"""Exercise the installed-style launcher through a disposable pseudo-terminal (Linux)."""
import os
from pathlib import Path
import pty
import signal
import tempfile
import time
import unittest


BINARY = Path(__file__).resolve().parents[2] / 'src-tauri/target/release/arp-poc'


@unittest.skipUnless(os.environ.get('DISPLAY') or os.environ.get('WAYLAND_DISPLAY'), 'no graphical session')
class LauncherTerminalTest(unittest.TestCase):
    def test_survives_terminal_close(self):
        self.assertTrue(BINARY.is_file(), 'build the release binary first')
        with tempfile.TemporaryDirectory(prefix='arpi-terminal-test-') as temporary:
            root = Path(temporary)
            project = root / 'project'
            project.mkdir()
            launcher = root / 'arpi'
            launcher.symlink_to(BINARY)
            pid, master = pty.fork()
            if pid == 0:
                os.environ['XDG_DATA_HOME'] = str(root / 'data')
                os.environ['XDG_CONFIG_HOME'] = str(root / 'config')
                os.environ['XDG_CACHE_HOME'] = str(root / 'cache')
                os.execv(launcher, [str(launcher), str(project)])
            app_pid = None
            try:
                deadline = time.monotonic() + 15
                while time.monotonic() < deadline:
                    exited, status = os.waitpid(pid, os.WNOHANG)
                    if exited:
                        self.assertEqual(os.waitstatus_to_exitcode(status), 0)
                        break
                    time.sleep(0.05)
                else:
                    self.fail('launcher did not return')
                for entry in Path('/proc').iterdir():
                    if not entry.name.isdigit():
                        continue
                    try:
                        args = (entry / 'cmdline').read_bytes().split(b'\0')
                        if b'--internal-detached' in args and os.fsencode(project) in args:
                            app_pid = int(entry.name)
                            break
                    except (FileNotFoundError, PermissionError, ProcessLookupError):
                        continue
                self.assertIsNotNone(app_pid, 'detached ArP process not found')
                self.assertEqual(os.getsid(app_pid), app_pid)
                os.close(master)
                master = None
                time.sleep(2)
                self.assertTrue(Path(f'/proc/{app_pid}').exists(), 'ArP exited when terminal closed')
                state = Path(f'/proc/{app_pid}/stat').read_text().split(') ', 1)[1][0]
                self.assertNotEqual(state, 'Z', 'ArP exited after terminal close')
            finally:
                if master is not None:
                    os.close(master)
                if app_pid is not None:
                    try:
                        # The test checked that this process is the leader of its own session.
                        os.killpg(app_pid, signal.SIGTERM)
                    except ProcessLookupError:
                        pass


if __name__ == '__main__':
    unittest.main()
