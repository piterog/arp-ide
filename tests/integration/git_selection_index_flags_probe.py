#!/usr/bin/env python3
"""Observe index entry flags when preparing a disposable private Git index."""

from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


class SelectionIndexFlagsProbe(unittest.TestCase):
    def test_replacing_entry_clears_special_flags_but_keeps_other_entry(self):
        for flag, expected_prefix in (("--assume-unchanged", b"h "),
                                      ("--skip-worktree", b"S ")):
            with self.subTest(flag=flag), tempfile.TemporaryDirectory(
                prefix="arp-selection-index-flags-"
            ) as temporary:
                repo = Path(temporary)
                env = {
                    "PATH": "/usr/bin:/bin", "HOME": str(repo), "LANG": "C",
                    "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
                }

                def git(*args, data=None, private=False):
                    command_env = dict(env)
                    if private:
                        command_env["GIT_INDEX_FILE"] = str(repo / "private-index")
                    return subprocess.run(
                        ["/usr/bin/git", *args], cwd=repo, env=command_env,
                        input=data, check=True, capture_output=True, timeout=10,
                    ).stdout

                git("init", "--initial-branch=main", "--template=")
                (repo / "file.txt").write_bytes(b"original\n")
                (repo / "other.txt").write_bytes(b"other staged\n")
                git("add", "--", "file.txt", "other.txt")
                git("update-index", flag, "--", "file.txt")
                git("update-index", "--skip-worktree", "--", "other.txt")
                self.assertTrue(git("ls-files", "-v", "--", "file.txt").startswith(expected_prefix))
                index = repo / ".git/index"
                original_index = index.read_bytes()
                shutil.copyfile(index, repo / "private-index")
                other_before = git("ls-files", "--stage", "-z", "--", "other.txt", private=True)
                other_flags_before = git("ls-files", "-v", "-z", "--", "other.txt", private=True)
                self.assertEqual(other_flags_before, b"S other.txt\0")
                oid = git("hash-object", "-w", "--no-filters", "--stdin", data=b"selected\n").strip()
                git("update-index", "-z", "--index-info", private=True,
                    data=b"100644 " + oid + b"\tfile.txt\0")
                self.assertTrue(git("ls-files", "-v", "--", "file.txt", private=True).startswith(b"H "))
                self.assertEqual(git("ls-files", "--stage", "-z", "--", "other.txt", private=True), other_before)
                self.assertEqual(git("ls-files", "-v", "-z", "--", "other.txt", private=True), other_flags_before)
                self.assertEqual(index.read_bytes(), original_index)
                self.assertEqual((repo / "file.txt").read_bytes(), b"original\n")


if __name__ == "__main__":
    unittest.main()
