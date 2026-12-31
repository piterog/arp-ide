#!/usr/bin/env python3
"""Exercise private Git index preparation; this is not an ArP sandbox implementation."""

import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import unittest


class SelectionSandboxProbe(unittest.TestCase):
    def test_private_index_preparation_does_not_touch_source(self):
        bwrap = shutil.which("bwrap")
        if not bwrap:
            self.skipTest("bubblewrap não está instalado")
        for object_format, oid_length in (("sha1", 40), ("sha256", 64)):
            with self.subTest(object_format=object_format), tempfile.TemporaryDirectory(
                prefix="arp-selection-sandbox-"
            ) as temporary:
                base = Path(temporary)
                repo, private = base / "repo", base / "private.git"
                repo.mkdir()
                env = {
                    "PATH": "/usr/bin:/bin", "HOME": str(base), "LANG": "C.UTF-8",
                    "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
                    "GIT_AUTHOR_NAME": "ArP fixture", "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
                    "GIT_COMMITTER_NAME": "ArP fixture", "GIT_COMMITTER_EMAIL": "fixture@example.invalid",
                }

                def git(*args):
                    return subprocess.run(["/usr/bin/git", *args], cwd=repo, env=env,
                                          check=True, capture_output=True, timeout=10).stdout

                git("init", "--initial-branch=main", "--template=", f"--object-format={object_format}")
                file = repo / "file.txt"
                other = repo / "other.txt"
                file.write_bytes(b"one\nmiddle\nthree\n")
                other.write_bytes(b"other\n")
                git("add", "file.txt", "other.txt")
                git("commit", "-m", "fixture")
                file.write_bytes(b"one\nstaged\nthree\n")
                other.write_bytes(b"other staged\n")
                git("add", "file.txt", "other.txt")
                index_before = (repo / ".git/index").read_bytes()
                head_before = git("rev-parse", "HEAD")
                head_file_before = (repo / ".git/HEAD").read_bytes()
                other_before = git("show", ":other.txt")
                object_dir = repo / ".git/objects"
                objects_before = {str(path.relative_to(object_dir)): path.read_bytes()
                                  for path in object_dir.rglob("*") if path.is_file()}
                file.write_bytes(b"ONE\nstaged\nTHREE\n")
                disk_before = file.read_bytes()
                sentinel = base / "outside-sentinel"
                sentinel.write_bytes(b"outside fixture")
                shutil.copytree(repo / ".git", private)
                config = (b"[core]\n repositoryformatversion = 0\n bare = true\n"
                          if object_format == "sha1" else
                          b"[core]\n repositoryformatversion = 1\n bare = true\n"
                          b"[extensions]\n objectformat = sha256\n")
                (private / "config").write_bytes(config)

                base_args = [
                    bwrap, "--unshare-all", "--die-with-parent", "--new-session",
                    "--ro-bind", "/usr", "/usr", "--symlink", "usr/lib64", "/lib64",
                    "--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp",
                    "--bind", str(private), "/private", "--chdir", "/private",
                    "--clearenv", "--setenv", "PATH", "/nonexistent",
                    "--setenv", "HOME", "/tmp", "--setenv", "LANG", "C",
                    "--setenv", "GIT_CONFIG_NOSYSTEM", "1",
                    "--setenv", "GIT_CONFIG_GLOBAL", "/dev/null",
                    "--setenv", "GIT_ATTR_NOSYSTEM", "1",
                    "--setenv", "GIT_TERMINAL_PROMPT", "0",
                    "--setenv", "GIT_ALLOW_PROTOCOL", "",
                ]

                def isolated(*args, data=None):
                    return subprocess.run(
                        [*base_args, "/usr/bin/git", "--git-dir=/private",
                         "-c", "core.hooksPath=/dev/null", *args],
                        input=data, check=True, capture_output=True, timeout=10,
                    ).stdout

                outside = subprocess.run([*base_args, "/usr/bin/test", "-e", str(sentinel)],
                                         check=False, capture_output=True, timeout=10)
                self.assertEqual(outside.returncode, 1)
                desired = b"ONE\nstaged\nthree\n"
                oid = isolated("hash-object", "-w", "--stdin", data=desired).strip()
                self.assertRegex(oid.decode(), f"^[0-9a-f]{{{oid_length}}}$")
                isolated("update-index", "-z", "--index-info",
                         data=b"100644 " + oid + b"\tfile.txt\0")
                self.assertEqual(isolated("show", ":file.txt"), desired)
                self.assertEqual(isolated("show", ":other.txt"), other_before)
                self.assertEqual((repo / ".git/index").read_bytes(), index_before)
                self.assertEqual((repo / ".git/HEAD").read_bytes(), head_file_before)
                self.assertEqual(git("rev-parse", "HEAD"), head_before)
                objects_after = {str(path.relative_to(object_dir)): path.read_bytes()
                                 for path in object_dir.rglob("*") if path.is_file()}
                self.assertEqual(objects_after, objects_before)
                self.assertEqual(file.read_bytes(), disk_before)
                self.assertEqual(sentinel.read_bytes(), b"outside fixture")
                self.assertFalse(re.search(rb"[^0-9a-f]", oid))


if __name__ == "__main__":
    unittest.main()
