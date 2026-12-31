#!/usr/bin/env python3
"""Explore OpenSSH config interpretation on synthetic files; no connection is made."""

import os
from pathlib import Path
import stat
import subprocess
import tempfile
import unittest
from unittest import mock


def fixture_account_config_absent(home_fd):
    """Research only: detect a config entry without reading or interpreting it.

    A True result is an observation, not a pinned absence or authorization.
    Errors must propagate; system and alternate config sources are not covered.
    """
    try:
        ssh_fd = os.open(".ssh", os.O_PATH | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC,
                         dir_fd=home_fd)
    except FileNotFoundError:
        return True
    try:
        try:
            os.stat("config", dir_fd=ssh_fd, follow_symlinks=False)
        except FileNotFoundError:
            return True
        return False
    finally:
        os.close(ssh_fd)


class SshConfigProbe(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="arp-ssh-config-probe-")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.config = self.root / "config"
        self.env = {"PATH": "/usr/bin:/bin", "HOME": str(self.root), "LC_ALL": "C"}

    def effective(self, *options):
        result = subprocess.run(
            ["/usr/bin/ssh", "-G", "-F", str(self.config), *options, "fixture-alias"],
            env=self.env, capture_output=True, text=True, check=True, timeout=10,
            stdin=subprocess.DEVNULL,
        )
        return dict(line.split(" ", 1) for line in result.stdout.splitlines() if " " in line)

    def test_alias_and_include_change_host_user_port_and_proxy(self):
        included = self.root / "included"
        included.write_text(
            "Host fixture-alias\n HostName target.invalid\n User fixture-user\n"
            " Port 2201\n ProxyJump jump.invalid\n", encoding="utf-8"
        )
        self.config.write_text(f"Include {included}\n", encoding="utf-8")
        effective = self.effective()
        self.assertEqual(effective["hostname"], "target.invalid")
        self.assertEqual(effective["user"], "fixture-user")
        self.assertEqual(effective["port"], "2201")
        self.assertIn("jump.invalid", effective["proxyjump"])

    def test_command_line_pins_selected_routing_fields_in_this_fixture(self):
        self.config.write_text(
            "Host fixture-alias\n HostName target.invalid\n Port 2201\n"
            " ProxyJump jump.invalid\n", encoding="utf-8"
        )
        effective = self.effective("-o", "HostName=fixture-alias", "-o", "Port=2222",
                                   "-o", "ProxyJump=none")
        self.assertEqual(effective["hostname"], "fixture-alias")
        self.assertEqual(effective["port"], "2222")
        # OpenSSH may omit a disabled proxy from -G output.
        self.assertNotIn("jump.invalid", effective.get("proxyjump", ""))

    def test_querying_config_can_execute_match_command(self):
        marker = self.root / "marker"
        self.config.write_text(
            f'Match exec "/usr/bin/touch {marker}"\n  User fixture-user\n', encoding="utf-8"
        )
        self.assertFalse(marker.exists())
        self.assertEqual(self.effective()["user"], "fixture-user")
        self.assertTrue(marker.is_file())

    def test_pinning_route_options_does_not_prevent_match_command(self):
        marker = self.root / "marker"
        self.config.write_text(
            f'Match exec "/usr/bin/touch {marker}"\n  ProxyJump jump.invalid\n',
            encoding="utf-8",
        )
        effective = self.effective("-o", "HostName=fixture-alias", "-o", "Port=2222",
                                   "-o", "ProxyCommand=none", "-o", "ProxyJump=none")
        self.assertEqual(effective["hostname"], "fixture-alias")
        self.assertEqual(effective["port"], "2222")
        self.assertTrue(marker.is_file())

    def test_config_can_execute_match_from_an_included_file(self):
        marker = self.root / "marker"
        included = self.root / "included"
        included.write_text(
            f'Match exec "/usr/bin/touch {marker}"\n  User fixture-user\n',
            encoding="utf-8",
        )
        self.config.write_text(f"Include {included}\n", encoding="utf-8")
        self.assertEqual(self.effective()["user"], "fixture-user")
        self.assertTrue(marker.is_file())

    def test_absence_check_does_not_pin_later_config_read(self):
        marker = self.root / "marker"
        self.assertFalse(self.config.exists())
        # Model a concurrent writer between an existence check and SSH's open.
        self.config.write_text(
            f'Match exec "/usr/bin/touch {marker}"\n  User fixture-user\n',
            encoding="utf-8",
        )
        self.assertEqual(self.effective()["user"], "fixture-user")
        self.assertTrue(marker.is_file())


class SshConfigPresenceProbe(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="arp-ssh-presence-probe-")
        self.addCleanup(self.temporary.cleanup)
        self.home = Path(self.temporary.name)
        self.home_fd = os.open(self.home, os.O_PATH | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC)
        self.addCleanup(os.close, self.home_fd)

    def test_missing_directory_and_missing_entry_are_observed_as_absent(self):
        self.assertTrue(fixture_account_config_absent(self.home_fd))
        (self.home / ".ssh").mkdir()
        self.assertTrue(fixture_account_config_absent(self.home_fd))

    def test_any_config_entry_is_rejected_without_interpretation(self):
        ssh_dir = self.home / ".ssh"
        ssh_dir.mkdir()
        config = ssh_dir / "config"
        marker = self.home / "marker"
        config.write_text(f'Match exec "/usr/bin/touch {marker}"\n', encoding="utf-8")
        self.assertFalse(fixture_account_config_absent(self.home_fd))
        self.assertFalse(marker.exists())
        config.unlink()
        config.symlink_to(self.home / "missing")
        self.assertFalse(fixture_account_config_absent(self.home_fd))
        config.unlink()
        os.mkfifo(config, mode=0o600)
        self.assertTrue(stat.S_ISFIFO(config.lstat().st_mode))
        self.assertFalse(fixture_account_config_absent(self.home_fd))

    def test_symlink_ssh_directory_is_not_followed(self):
        outside = self.home / "other"
        outside.mkdir()
        (self.home / ".ssh").symlink_to(outside, target_is_directory=True)
        with self.assertRaises(OSError):
            fixture_account_config_absent(self.home_fd)

    def test_stat_error_is_not_treated_as_absence(self):
        (self.home / ".ssh").mkdir()
        with mock.patch("os.stat", side_effect=PermissionError("fixture")):
            with self.assertRaises(PermissionError):
                fixture_account_config_absent(self.home_fd)

    def test_observation_does_not_stop_config_creation(self):
        ssh_dir = self.home / ".ssh"
        ssh_dir.mkdir()
        self.assertTrue(fixture_account_config_absent(self.home_fd))
        (ssh_dir / "config").write_text("Host fixture\n HostName example.invalid\n", encoding="utf-8")
        self.assertFalse(fixture_account_config_absent(self.home_fd))

    def test_pinned_ssh_directory_does_not_pin_its_home_path(self):
        ssh_dir = self.home / ".ssh"
        old_dir = self.home / "old-ssh"
        replacement = self.home / "replacement"
        ssh_dir.mkdir()
        replacement.mkdir()
        (replacement / "config").write_text("Host fixture\n HostName example.invalid\n",
                                             encoding="utf-8")
        real_stat = os.stat

        def replace_before_stat(path, *args, **kwargs):
            os.rename(ssh_dir, old_dir)
            os.rename(replacement, ssh_dir)
            return real_stat(path, *args, **kwargs)

        with mock.patch("os.stat", side_effect=replace_before_stat):
            self.assertTrue(fixture_account_config_absent(self.home_fd))
        self.assertTrue((ssh_dir / "config").is_file())


if __name__ == "__main__":
    unittest.main()
