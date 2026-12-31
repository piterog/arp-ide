#!/usr/bin/env python3
"""Probe Git's HEAD lock behavior in a disposable repository."""

import os
from pathlib import Path
import subprocess
import tempfile
import unittest


class HeadLockProbe(unittest.TestCase):
    def test_head_lock_can_leave_switch_with_partial_worktree_changes(self):
        with tempfile.TemporaryDirectory(prefix="arp-git-head-lock-probe-") as temporary:
            root = Path(temporary)
            env = {"PATH": "/usr/bin:/bin", "HOME": str(root), "LANG": "C.UTF-8",
                   "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
                   "GIT_AUTHOR_NAME": "ArP fixture", "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
                   "GIT_COMMITTER_NAME": "ArP fixture", "GIT_COMMITTER_EMAIL": "fixture@example.invalid"}

            def git(*args, check=True):
                return subprocess.run(["/usr/bin/git", *args], cwd=root, env=env,
                                      check=check, capture_output=True, timeout=10)

            git("init", "--initial-branch=main", "--template=")
            (root / "fixture.txt").write_text("fixture\n", encoding="utf-8")
            git("add", "fixture.txt")
            git("commit", "-m", "fixture")
            git("switch", "-c", "other")
            (root / "fixture.txt").write_text("other branch\n", encoding="utf-8")
            git("commit", "-am", "other")
            git("switch", "main")
            before_head = (root / ".git/HEAD").read_bytes()
            before_index = (root / ".git/index").read_bytes()
            lock = root / ".git/HEAD.lock"
            fd = os.open(lock, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_CLOEXEC, 0o600)
            try:
                self.assertNotEqual(git("symbolic-ref", "HEAD", "refs/heads/other", check=False).returncode, 0)
                self.assertNotEqual(git("switch", "other", check=False).returncode, 0)
                self.assertEqual((root / ".git/HEAD").read_bytes(), before_head)
                self.assertNotEqual((root / ".git/index").read_bytes(), before_index)
                self.assertEqual((root / "fixture.txt").read_text(encoding="utf-8"), "other branch\n")
                self.assertEqual(git("show", ":fixture.txt").stdout, b"other branch\n")
                self.assertTrue(lock.is_file())
            finally:
                os.close(fd)
                lock.unlink()
            git("switch", "other")
            self.assertEqual(git("branch", "--show-current").stdout.strip(), b"other")


if __name__ == "__main__":
    unittest.main()
