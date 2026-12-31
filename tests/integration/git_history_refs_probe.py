#!/usr/bin/env python3
"""Probe a bounded local history over explicitly captured fixture refs."""

from pathlib import Path
import subprocess
import tempfile
import unittest


class HistoryRefsProbe(unittest.TestCase):
    def test_separate_ref_reads_can_observe_a_mixed_state(self):
        with tempfile.TemporaryDirectory(prefix="arp-history-ref-race-probe-") as temporary:
            root = Path(temporary)
            env = {"PATH": "/usr/bin:/bin", "HOME": str(root), "LANG": "C.UTF-8",
                   "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
                   "GIT_AUTHOR_NAME": "ArP fixture", "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
                   "GIT_COMMITTER_NAME": "ArP fixture", "GIT_COMMITTER_EMAIL": "fixture@example.invalid"}
            def git(*args, data=None):
                return subprocess.run(["/usr/bin/git", *args], cwd=root, env=env,
                                      input=data, check=True, capture_output=True, timeout=10).stdout
            git("init", "--initial-branch=main", "--template=")
            git("commit", "--allow-empty", "-m", "base")
            old = git("rev-parse", "HEAD").strip().decode()
            git("commit", "--allow-empty", "-m", "next")
            new = git("rev-parse", "HEAD").strip().decode()
            for name in ("a", "b"):
                git("update-ref", f"refs/remotes/demo/{name}", old)
            first = git("rev-parse", "refs/remotes/demo/a").strip().decode()
            transaction = (f"start\nupdate refs/remotes/demo/a {new} {old}\n"
                           f"update refs/remotes/demo/b {new} {old}\nprepare\ncommit\n")
            git("update-ref", "--stdin", data=transaction.encode())
            second = git("rev-parse", "refs/remotes/demo/b").strip().decode()
            self.assertEqual((first, second), (old, new))
            self.assertEqual(git("rev-parse", "refs/remotes/demo/a").strip().decode(), new)

    def test_unborn_head_has_no_commit_or_branch_tips(self):
        for object_format in ("sha1", "sha256"):
            with self.subTest(object_format=object_format), tempfile.TemporaryDirectory(
                prefix="arp-unborn-history-probe-"
            ) as temporary:
                root = Path(temporary)
                env = {"PATH": "/usr/bin:/bin", "HOME": str(root), "LANG": "C.UTF-8",
                       "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null"}
                def git(*args, check=True):
                    return subprocess.run(["/usr/bin/git", *args], cwd=root, env=env,
                                          check=check, capture_output=True, timeout=10)
                git("init", "--initial-branch=main", "--template=", f"--object-format={object_format}")
                self.assertEqual(git("for-each-ref", "refs/heads", "refs/remotes").stdout, b"")
                self.assertNotEqual(git("rev-parse", "--verify", "HEAD", check=False).returncode, 0)
                self.assertEqual(git("symbolic-ref", "HEAD").stdout.strip(), b"refs/heads/main")

    def test_divergent_tips_and_remote_are_included_but_tag_only_commit_is_not(self):
        for object_format in ("sha1", "sha256"):
            with self.subTest(object_format=object_format), tempfile.TemporaryDirectory(
                prefix="arp-history-refs-probe-"
            ) as temporary:
                root = Path(temporary)
                env = {"PATH": "/usr/bin:/bin", "HOME": str(root), "LANG": "C.UTF-8",
                       "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
                       "GIT_AUTHOR_NAME": "ArP fixture", "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
                       "GIT_COMMITTER_NAME": "ArP fixture", "GIT_COMMITTER_EMAIL": "fixture@example.invalid"}

                def git(*args, data=None):
                    return subprocess.run(["/usr/bin/git", *args], cwd=root, env=env,
                                          input=data, check=True, capture_output=True, timeout=10).stdout

                git("init", "--initial-branch=main", "--template=", f"--object-format={object_format}")
                file = root / "fixture.txt"
                file.write_text("base\n", encoding="utf-8")
                git("add", "fixture.txt")
                git("commit", "-m", "base")
                base = git("rev-parse", "HEAD").strip().decode()
                tree = git("rev-parse", "HEAD^{tree}").strip().decode()
                git("switch", "-c", "side")
                file.write_text("side\n", encoding="utf-8")
                git("commit", "-am", "side")
                side = git("rev-parse", "HEAD").strip().decode()
                git("switch", "main")
                file.write_text("main\n", encoding="utf-8")
                git("commit", "-am", "main")
                main = git("rev-parse", "HEAD").strip().decode()
                remote = git("commit-tree", tree, "-p", base, data=b"remote\n").strip().decode()
                tag_only = git("commit-tree", tree, "-p", base, data=b"tag only\n").strip().decode()
                git("update-ref", "refs/remotes/demo/remote", remote)
                git("tag", "unrelated", tag_only)
                revisions = sorted({main, side, remote})
                output = git("rev-list", "--topo-order", "--parents", "--end-of-options",
                             *revisions, "--").decode().splitlines()
                graph = [line.split() for line in output]
                commits = [row[0] for row in graph]
                self.assertEqual(set(commits), {main, side, remote, base})
                self.assertNotIn(tag_only, commits)
                self.assertEqual(len(commits), len(set(commits)))
                positions = {oid: index for index, oid in enumerate(commits)}
                for row in graph:
                    for parent in row[1:]:
                        self.assertLess(positions[row[0]], positions[parent])

                # A merge tip preserves both parents and keeps topological order.
                merge = git("commit-tree", tree, "-p", main, "-p", side,
                            data=b"merge\n").strip().decode()
                git("update-ref", "refs/heads/merged", merge)
                merge_graph = [line.split() for line in git(
                    "rev-list", "--topo-order", "--parents", "--end-of-options",
                    merge, remote, "--").decode().splitlines()]
                self.assertEqual(merge_graph[0], [merge, main, side])
                merge_positions = {row[0]: index for index, row in enumerate(merge_graph)}
                for row in merge_graph:
                    for parent in row[1:]:
                        self.assertLess(merge_positions[row[0]], merge_positions[parent])

                # Packed refs and a symbolic remote HEAD must not add a new tip.
                git("symbolic-ref", "refs/remotes/demo/HEAD", "refs/remotes/demo/remote")
                git("pack-refs", "--all")
                records = git("for-each-ref", "--format=%(refname) %(objectname) %(symref)",
                              "refs/heads", "refs/remotes").decode().splitlines()
                direct_tips = {fields[1] for line in records
                               if len(fields := line.split()) == 2}
                self.assertEqual(direct_tips, {main, side, remote, merge})
                self.assertTrue(any(line.startswith("refs/remotes/demo/HEAD ") and
                                    line.endswith("refs/remotes/demo/remote") for line in records))

                # A detached commit is additional only when explicitly included.
                detached = git("commit-tree", tree, "-p", base,
                               data=b"detached\n").strip().decode()
                git("checkout", "--detach", detached)
                tips_with_head = sorted(direct_tips | {detached})
                with_head = git("rev-list", "--topo-order", "--end-of-options",
                                *tips_with_head, "--").decode().splitlines()
                self.assertEqual(set(with_head), {main, side, remote, merge, base, detached})
                self.assertEqual(len(with_head), len(set(with_head)))
                self.assertNotIn(tag_only, with_head)

                # A shallow clone omits parents even though the source has them.
                shallow = root / "shallow-fixture"
                git("clone", "--quiet", "--no-checkout", "--depth=1", "--branch=main",
                    root.as_uri(), str(shallow))
                shallow_history = git("-C", str(shallow), "rev-list", "--parents", "HEAD")
                self.assertEqual(shallow_history.decode().splitlines(), [main])
                self.assertEqual(git("-C", str(shallow), "rev-parse", "--is-shallow-repository")
                                 .strip(), b"true")


if __name__ == "__main__":
    unittest.main()
