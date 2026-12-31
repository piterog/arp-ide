#!/usr/bin/env python3
"""Probe a fixed partial patch in a private index; not a product implementation."""

import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


class PartialIndexProbe(unittest.TestCase):
    def test_partial_patch_preserves_real_index_and_unselected_worktree_lines(self):
        for eol in (b"\n", b"\r\n"):
            for final_newline in (False, True):
                with self.subTest(eol=eol, final_newline=final_newline), tempfile.TemporaryDirectory(
                    prefix="arp-partial-index-probe-"
                ) as temporary:
                    root = Path(temporary)
                    env = {
                        "PATH": "/usr/bin:/bin", "HOME": str(root), "LANG": "C.UTF-8",
                        "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
                        "GIT_AUTHOR_NAME": "ArP fixture", "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
                        "GIT_COMMITTER_NAME": "ArP fixture", "GIT_COMMITTER_EMAIL": "fixture@example.invalid",
                    }

                    def git(*args, data=None, extra_env=None):
                        return subprocess.run(
                            ["/usr/bin/git", *args], cwd=root, env={**env, **(extra_env or {})},
                            input=data, check=True, capture_output=True, timeout=10,
                        ).stdout

                    def content(first, middle, last):
                        return eol.join((first, middle, last)) + (eol if final_newline else b"")

                    git("init", "--initial-branch=main", "--template=")
                    path = root / "fixture.txt"
                    path.write_bytes(content(b"one", b"middle", b"three"))
                    git("add", "fixture.txt")
                    git("commit", "-m", "fixture")
                    path.write_bytes(content(b"one", b"staged", b"three"))
                    git("add", "fixture.txt")
                    actual_index = (root / ".git/index").read_bytes()
                    private_index = root / "private-index"
                    shutil.copyfile(root / ".git/index", private_index)
                    path.write_bytes(content(b"ONE", b"staged", b"THREE"))
                    disk = path.read_bytes()
                    patch = (
                        b"diff --git a/fixture.txt b/fixture.txt\n"
                        b"--- a/fixture.txt\n+++ b/fixture.txt\n@@ -1 +1 @@\n"
                        + b"-one" + eol + b"+ONE" + eol
                    )
                    private_env = {"GIT_INDEX_FILE": str(private_index)}
                    git("apply", "--cached", "--unidiff-zero", "--whitespace=nowarn", "-",
                        data=patch, extra_env=private_env)
                    self.assertEqual(
                        git("show", ":fixture.txt", extra_env=private_env),
                        content(b"ONE", b"staged", b"three"),
                    )
                    self.assertEqual((root / ".git/index").read_bytes(), actual_index)
                    self.assertEqual(path.read_bytes(), disk)

                    self.assertEqual(git("show", ":fixture.txt"), content(b"one", b"staged", b"three"))
                    git("apply", "--cached", "--reverse", "--unidiff-zero", "--whitespace=nowarn", "-",
                        data=patch, extra_env=private_env)
                    self.assertEqual(
                        git("show", ":fixture.txt", extra_env=private_env),
                        content(b"one", b"staged", b"three"),
                    )
                    self.assertEqual((root / ".git/index").read_bytes(), actual_index)
                    self.assertEqual(path.read_bytes(), disk)

                    # Select the last changed line, including the no-newline marker.
                    last_patch = (
                        b"diff --git a/fixture.txt b/fixture.txt\n"
                        b"--- a/fixture.txt\n+++ b/fixture.txt\n@@ -3 +3 @@\n"
                        + (b"-three" + eol + b"+THREE" + eol if final_newline else
                           b"-three\n\\ No newline at end of file\n"
                           b"+THREE\n\\ No newline at end of file\n")
                    )
                    git("apply", "--cached", "--unidiff-zero", "--whitespace=nowarn", "-",
                        data=last_patch, extra_env=private_env)
                    self.assertEqual(
                        git("show", ":fixture.txt", extra_env=private_env),
                        content(b"one", b"staged", b"THREE"),
                    )
                    self.assertEqual((root / ".git/index").read_bytes(), actual_index)
                    self.assertEqual(path.read_bytes(), disk)
                    git("apply", "--cached", "--reverse", "--unidiff-zero", "--whitespace=nowarn", "-",
                        data=last_patch, extra_env=private_env)
                    self.assertEqual(
                        git("show", ":fixture.txt", extra_env=private_env),
                        content(b"one", b"staged", b"three"),
                    )
                    self.assertEqual((root / ".git/index").read_bytes(), actual_index)
                    self.assertEqual(path.read_bytes(), disk)


if __name__ == "__main__":
    unittest.main()
