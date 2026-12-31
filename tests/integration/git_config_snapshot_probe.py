#!/usr/bin/env python3
"""Probe parsing an isolated Git configuration file without following includes."""

import errno
import os
from pathlib import Path
import subprocess
import tempfile
import unittest


class ConfigSnapshotProbe(unittest.TestCase):
    def test_git_reads_snapshot_from_stdin_without_following_includes(self):
        with tempfile.TemporaryDirectory(prefix="arp-config-stdin-probe-") as temporary:
            root = Path(temporary)
            included = root / "included"
            included.write_text("[arp]\n hidden = do-not-read\n", encoding="utf-8")
            snapshot = (f'[include]\n path = "{included}"\n'
                        '[remote "origin"]\n url = https://example.invalid/repo.git\n').encode()
            env = {"PATH": "/usr/bin:/bin", "HOME": str(root),
                   "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null"}
            result = subprocess.run(
                ["/usr/bin/git", "config", "--file", "-", "--no-includes", "--null", "--list"],
                cwd=root, env=env, input=snapshot, check=True, capture_output=True, timeout=10,
            )
            self.assertIn(b"include.path\n" + str(included).encode() + b"\0", result.stdout)
            self.assertIn(b"remote.origin.url\nhttps://example.invalid/repo.git\0", result.stdout)
            self.assertNotIn(b"arp.hidden", result.stdout)

    def test_valid_partial_url_can_be_observed_during_an_in_place_save(self):
        with tempfile.TemporaryDirectory(prefix="arp-config-partial-save-") as temporary:
            root = Path(temporary)
            config = root / "config"
            env = {"PATH": "/usr/bin:/bin", "HOME": str(root),
                   "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null"}
            # The writer has not completed its intended URL, but this intermediate
            # state is still valid Git config and is syntactically an HTTPS URL.
            with config.open("wb", buffering=0) as writer:
                writer.write(b'[remote "origin"]\n url = https://exam')
                partial = subprocess.run(
                    ["/usr/bin/git", "config", "--file", str(config), "--no-includes",
                     "--get", "remote.origin.url"],
                    env=env, check=True, capture_output=True, timeout=10,
                ).stdout
                writer.write(b'ple.invalid/repo.git\n')
            complete = subprocess.run(
                ["/usr/bin/git", "config", "--file", str(config), "--no-includes",
                 "--get", "remote.origin.url"],
                env=env, check=True, capture_output=True, timeout=10,
            ).stdout
            self.assertEqual(partial, b"https://exam\n")
            self.assertEqual(complete, b"https://example.invalid/repo.git\n")

    def test_open_descriptor_does_not_freeze_in_place_file_content(self):
        with tempfile.TemporaryDirectory(prefix="arp-config-in-place-probe-") as temporary:
            source = Path(temporary) / "config"
            source.write_text("before\n", encoding="utf-8")
            fd = os.open(source, os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC)
            try:
                source.write_text("after\n", encoding="utf-8")
                self.assertEqual(os.read(fd, 64), b"after\n")
            finally:
                os.close(fd)

    def test_open_descriptor_keeps_selected_config_after_path_replacement(self):
        with tempfile.TemporaryDirectory(prefix="arp-config-fd-probe-") as temporary:
            root = Path(temporary)
            source, replacement, captured = root / "config", root / "replacement", root / "captured"
            source.write_text("[arp]\n marker = original\n", encoding="utf-8")
            replacement.write_text("[arp]\n marker = replacement\n", encoding="utf-8")
            fd = os.open(source, os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC)
            try:
                os.replace(replacement, source)
                content = os.read(fd, 65537)
                self.assertLessEqual(len(content), 65536)
                captured.write_bytes(content)
            finally:
                os.close(fd)
            env = {"PATH": "/usr/bin:/bin", "HOME": str(root),
                   "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null"}
            result = subprocess.run(
                ["/usr/bin/git", "config", "--file", str(captured), "--no-includes",
                 "--get", "arp.marker"],
                env=env, check=True, capture_output=True, timeout=10,
            )
            self.assertEqual(result.stdout, b"original\n")
            self.assertIn("replacement", source.read_text(encoding="utf-8"))
            link = root / "config-link"
            link.symlink_to(source)
            with self.assertRaises(OSError) as error:
                os.open(link, os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC)
            self.assertEqual(error.exception.errno, errno.ELOOP)

    def test_config_queries_do_not_follow_includes_and_fail_on_malformed_input(self):
        with tempfile.TemporaryDirectory(prefix="arp-config-query-probe-") as temporary:
            root = Path(temporary)
            config, included = root / "config", root / "included"
            included.write_text("[arp]\n hidden = included-value\n", encoding="utf-8")
            config.write_text(
                f'[include]\n path = "{included}"\n'
                f'[includeIf "gitdir:{root}/"]\n path = "{included}"\n'
                '[branch "feature.topic"]\n remote = origin\n merge = refs/heads/main\n'
                '[remote "origin"]\n url = https://example.invalid/repo.git\n',
                encoding="utf-8",
            )
            env = {"PATH": "/usr/bin:/bin", "HOME": str(root),
                   "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null"}

            def query(*args, check=True):
                return subprocess.run(
                    ["/usr/bin/git", "config", "--file", str(config), "--no-includes", *args],
                    env=env, check=check, capture_output=True, timeout=10,
                )

            entries = query("--null", "--list").stdout.split(b"\0")
            self.assertIn(b"include.path\n" + str(included).encode(), entries)
            self.assertTrue(any(entry.startswith(b"includeif.") for entry in entries))
            self.assertNotIn(b"arp.hidden\nincluded-value", entries)
            self.assertEqual(query("--get", "branch.feature.topic.remote").stdout, b"origin\n")
            self.assertEqual(query("--get", "branch.feature.topic.merge").stdout,
                             b"refs/heads/main\n")
            self.assertEqual(query("--get", "remote.origin.url").stdout,
                             b"https://example.invalid/repo.git\n")
            with config.open("a", encoding="utf-8") as stream:
                stream.write(" url = https://second.invalid/repo.git\n")
            self.assertEqual(
                query("--get-all", "remote.origin.url").stdout.splitlines(),
                [b"https://example.invalid/repo.git", b"https://second.invalid/repo.git"],
            )
            config.write_text('[branch "unterminated]\n remote = origin\n', encoding="utf-8")
            self.assertNotEqual(query("--null", "--list", check=False).returncode, 0)


if __name__ == "__main__":
    unittest.main()
