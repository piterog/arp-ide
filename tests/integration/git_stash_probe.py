#!/usr/bin/env python3
"""Probe Git stash behavior only in disposable local repositories."""

from pathlib import Path
import subprocess
import tempfile
import unittest


class StashProbe(unittest.TestCase):
    def test_conflicting_apply_preserves_entry_but_can_change_other_file(self):
        with tempfile.TemporaryDirectory(prefix="arp-stash-conflict-probe-") as temporary:
            root = Path(temporary)
            env = {"PATH": "/usr/bin:/bin", "HOME": str(root), "LANG": "C.UTF-8",
                   "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
                   "GIT_AUTHOR_NAME": "ArP fixture", "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
                   "GIT_COMMITTER_NAME": "ArP fixture", "GIT_COMMITTER_EMAIL": "fixture@example.invalid"}

            def git(*args, check=True):
                return subprocess.run(["/usr/bin/git", *args], cwd=root, env=env,
                                      check=check, capture_output=True, timeout=10)

            git("init", "--initial-branch=main", "--template=")
            first, second = root / "first.txt", root / "second.txt"
            first.write_text("base\n", encoding="utf-8")
            second.write_text("base\n", encoding="utf-8")
            git("add", "first.txt", "second.txt")
            git("commit", "-m", "fixture")
            first.write_text("stash\n", encoding="utf-8")
            second.write_text("stash\n", encoding="utf-8")
            git("stash", "push", "-m", "fixture")
            stash = git("rev-parse", "refs/stash").stdout
            first.write_text("current\n", encoding="utf-8")
            git("commit", "-am", "conflicting fixture")
            result = git("stash", "apply", "--index", "stash@{0}", check=False)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(git("rev-parse", "refs/stash").stdout, stash)
            self.assertIn(b"first.txt", git("diff", "--name-only", "--diff-filter=U").stdout)
            self.assertEqual(second.read_text(encoding="utf-8"), "stash\n")

    def test_stash_positions_change_after_another_stash_is_created(self):
        with tempfile.TemporaryDirectory(prefix="arp-stash-order-probe-") as temporary:
            root = Path(temporary)
            env = {"PATH": "/usr/bin:/bin", "HOME": str(root), "LANG": "C.UTF-8",
                   "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
                   "GIT_AUTHOR_NAME": "ArP fixture", "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
                   "GIT_COMMITTER_NAME": "ArP fixture", "GIT_COMMITTER_EMAIL": "fixture@example.invalid"}

            def git(*args):
                return subprocess.run(["/usr/bin/git", *args], cwd=root, env=env,
                                      check=True, capture_output=True, timeout=10).stdout

            git("init", "--initial-branch=main", "--template=")
            file = root / "tracked.txt"
            file.write_text("base\n", encoding="utf-8")
            git("add", "tracked.txt")
            git("commit", "-m", "fixture")
            file.write_text("first\n", encoding="utf-8")
            git("stash", "push", "-m", "first")
            selected = git("rev-parse", "stash@{0}")
            file.write_text("second\n", encoding="utf-8")
            git("stash", "push", "-m", "second")
            second = git("rev-parse", "stash@{0}")
            self.assertNotEqual(second, selected)
            self.assertEqual(git("rev-parse", "stash@{1}"), selected)
            # Git permits apply by object id, but drop does not accept this id
            # as a stable stash selector in the tested version.
            dropped = subprocess.run(
                ["/usr/bin/git", "stash", "drop", selected.strip().decode()],
                cwd=root, env=env, check=False, capture_output=True, timeout=10,
            )
            self.assertNotEqual(dropped.returncode, 0)
            self.assertEqual(git("rev-parse", "stash@{0}"), second)
            self.assertEqual(git("rev-parse", "stash@{1}"), selected)
            # Applying by the captured object avoids selecting the new position zero
            # in this single-process fixture; it does not solve concurrent mutation.
            git("stash", "apply", "--index", selected.strip().decode())
            self.assertEqual(file.read_text(encoding="utf-8"), "first\n")
            self.assertEqual(git("rev-parse", "stash@{0}"), second)
            self.assertEqual(git("rev-parse", "stash@{1}"), selected)

    def test_stash_apply_index_restores_fixture_and_preserves_untracked_file(self):
        with tempfile.TemporaryDirectory(prefix="arp-stash-probe-") as temporary:
            root = Path(temporary)
            env = {"PATH": "/usr/bin:/bin", "HOME": str(root), "LANG": "C.UTF-8",
                   "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
                   "GIT_AUTHOR_NAME": "ArP fixture", "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
                   "GIT_COMMITTER_NAME": "ArP fixture", "GIT_COMMITTER_EMAIL": "fixture@example.invalid"}

            def git(*args):
                return subprocess.run(["/usr/bin/git", *args], cwd=root, env=env,
                                      check=True, capture_output=True, timeout=10).stdout

            git("init", "--initial-branch=main", "--template=")
            file = root / "tracked.txt"
            file.write_bytes(b"original\n")
            git("add", "tracked.txt")
            git("commit", "-m", "fixture")
            head = git("rev-parse", "HEAD")
            file.write_bytes(b"staged\n")
            git("add", "tracked.txt")
            staged = git("show", ":tracked.txt")
            file.write_bytes(b"staged\nunstaged\n")
            before = file.read_bytes()
            untracked = root / "untracked.txt"
            untracked.write_bytes(b"keep untracked\n")
            git("stash", "push", "-m", "fixture")
            self.assertEqual(file.read_bytes(), b"original\n")
            self.assertEqual(untracked.read_bytes(), b"keep untracked\n")
            stash = git("rev-parse", "refs/stash")
            git("stash", "apply", "--index", "stash@{0}")
            self.assertEqual(file.read_bytes(), before)
            self.assertEqual(git("show", ":tracked.txt"), staged)
            self.assertEqual(untracked.read_bytes(), b"keep untracked\n")
            self.assertEqual(git("rev-parse", "HEAD"), head)
            self.assertEqual(git("rev-parse", "refs/stash"), stash)

    def test_stash_apply_does_not_overwrite_untracked_fixture_collision(self):
        with tempfile.TemporaryDirectory(prefix="arp-stash-collision-probe-") as temporary:
            root = Path(temporary)
            env = {"PATH": "/usr/bin:/bin", "HOME": str(root), "LANG": "C.UTF-8",
                   "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
                   "GIT_AUTHOR_NAME": "ArP fixture", "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
                   "GIT_COMMITTER_NAME": "ArP fixture", "GIT_COMMITTER_EMAIL": "fixture@example.invalid"}

            def git(*args, check=True):
                return subprocess.run(["/usr/bin/git", *args], cwd=root, env=env,
                                      check=check, capture_output=True, timeout=10)

            git("init", "--initial-branch=main", "--template=")
            (root / "base.txt").write_text("base\n", encoding="utf-8")
            git("add", "base.txt")
            git("commit", "-m", "fixture")
            head = git("rev-parse", "HEAD").stdout
            added = root / "added.txt"
            added.write_text("stashed tracked file\n", encoding="utf-8")
            git("add", "added.txt")
            git("stash", "push", "-m", "fixture")
            stash = git("rev-parse", "refs/stash").stdout
            self.assertFalse(added.exists())
            added.write_text("untracked file to preserve\n", encoding="utf-8")
            result = git("stash", "apply", "--index", "stash@{0}", check=False)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(added.read_text(encoding="utf-8"), "untracked file to preserve\n")
            self.assertEqual(git("rev-parse", "HEAD").stdout, head)
            self.assertEqual(git("rev-parse", "refs/stash").stdout, stash)
            self.assertNotEqual(git("ls-files", "--error-unmatch", "added.txt", check=False).returncode, 0)


if __name__ == "__main__":
    unittest.main()
