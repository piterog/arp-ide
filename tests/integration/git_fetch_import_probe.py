#!/usr/bin/env python3
"""Probe local Git object import and ref transactions, not ArP's security boundary."""

import os
from pathlib import Path
import subprocess
import tempfile
import unittest


class FetchImportProbe(unittest.TestCase):
    def test_local_object_import_and_compare_and_swap_refs(self):
        for object_format in ("sha1", "sha256"):
            with self.subTest(object_format=object_format), tempfile.TemporaryDirectory(
                prefix="arp-fetch-import-"
            ) as temporary:
                root = Path(temporary)
                env = {
                    "PATH": "/usr/bin:/bin",
                    "HOME": str(root),
                    "LANG": "C.UTF-8",
                    "GIT_CONFIG_NOSYSTEM": "1",
                    "GIT_CONFIG_GLOBAL": "/dev/null",
                    "GIT_TERMINAL_PROMPT": "0",
                    "GIT_ALLOW_PROTOCOL": "file",
                    "GIT_AUTHOR_NAME": "ArP fixture",
                    "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
                    "GIT_COMMITTER_NAME": "ArP fixture",
                    "GIT_COMMITTER_EMAIL": "fixture@example.invalid",
                }

                def git(cwd, *args, data=None, check=True):
                    return subprocess.run(
                        ["/usr/bin/git", *args],
                        cwd=cwd,
                        env=env,
                        input=data,
                        capture_output=True,
                        check=check,
                        timeout=15,
                    )

                git(root, "init", "--bare", "--initial-branch=main",
                    f"--object-format={object_format}", "remote.git")
                git(root, "init", "--initial-branch=main",
                    f"--object-format={object_format}", "source")
                source = root / "source"
                (source / "fixture.txt").write_text("base\n", encoding="utf-8")
                git(source, "add", "fixture.txt")
                git(source, "commit", "-m", "base")
                git(source, "remote", "add", "origin", str(root / "remote.git"))
                git(source, "push", "-u", "origin", "main")
                git(root, "clone", str(root / "remote.git"), "client")
                git(root, "clone", "--bare", str(root / "remote.git"), "scratch.git")
                client, scratch = root / "client", root / "scratch.git"
                before = git(client, "rev-parse", "HEAD").stdout.strip().decode()
                index = (client / ".git/index").read_bytes()
                worktree = (client / "fixture.txt").read_bytes()
                (source / "fixture.txt").write_text("remote update\n", encoding="utf-8")
                git(source, "commit", "-am", "remote update")
                git(source, "push", "origin", "main")
                git(scratch, "fetch", "--no-tags", "--no-write-fetch-head", "--",
                    str(root / "remote.git"), "+refs/heads/main:refs/heads/main")
                new = git(scratch, "rev-parse", "refs/heads/main").stdout.strip().decode()
                pack = git(scratch, "pack-objects", "--stdout", "--revs",
                           data=(new + "\n").encode()).stdout
                git(client, "index-pack", "--stdin", data=pack)

                main = "refs/remotes/origin/main"
                feature = "refs/remotes/origin/feature"
                git(client, "update-ref", feature, before)
                zero = "0" * len(before)
                stale = (f"start\nupdate {main} {new} {before}\n"
                         f"update {feature} {new} {zero}\nprepare\ncommit\n").encode()
                self.assertNotEqual(git(client, "update-ref", "--stdin", data=stale,
                                        check=False).returncode, 0)
                self.assertEqual(git(client, "rev-parse", main).stdout.strip().decode(), before)
                self.assertEqual(git(client, "rev-parse", feature).stdout.strip().decode(), before)
                # Object import precedes the ref transaction and is not rolled back by it.
                git(client, "cat-file", "-e", new)
                git(client, "branch", "side")
                git(client, "symbolic-ref", "HEAD", "refs/heads/side")
                transaction = ("start\noption no-deref\nsymref-verify HEAD refs/heads/main\n"
                               f"update {main} {new} {before}\n"
                               f"update {feature} {new} {before}\nprepare\ncommit\n").encode()
                self.assertNotEqual(git(client, "update-ref", "--stdin", data=transaction,
                                        check=False).returncode, 0)
                self.assertEqual(git(client, "rev-parse", main).stdout.strip().decode(), before)
                self.assertEqual(git(client, "rev-parse", feature).stdout.strip().decode(), before)
                git(client, "symbolic-ref", "HEAD", "refs/heads/main")
                git(client, "update-ref", "--stdin", data=transaction)
                self.assertEqual(git(client, "rev-parse", main).stdout.strip().decode(), new)
                self.assertEqual(git(client, "rev-parse", feature).stdout.strip().decode(), new)
                self.assertEqual(git(client, "rev-parse", "HEAD").stdout.strip().decode(), before)
                self.assertEqual((client / ".git/index").read_bytes(), index)
                self.assertEqual((client / "fixture.txt").read_bytes(), worktree)


if __name__ == "__main__":
    unittest.main()
