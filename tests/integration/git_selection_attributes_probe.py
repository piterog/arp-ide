#!/usr/bin/env python3
"""Probe Git conversion behavior in disposable fixtures, not the ArP executor."""

from pathlib import Path
import subprocess
import tempfile
import unittest


class SelectionAttributesProbe(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="arp-selection-attributes-")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.repo = self.root / "repo"
        self.repo.mkdir()
        self.env = {
            "PATH": "/usr/bin:/bin",
            "HOME": str(self.root),
            "XDG_CONFIG_HOME": str(self.root / "xdg"),
            "LANG": "C.UTF-8",
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_CONFIG_GLOBAL": str(self.root / "global-config"),
        }
        self.git("init", "--initial-branch=main", "--template=")

    def git(self, *args, data=None):
        return subprocess.run(
            ["/usr/bin/git", *args], cwd=self.repo, env=self.env,
            input=data, check=True, capture_output=True, timeout=10,
        ).stdout

    def test_autocrlf_converts_even_without_explicit_attributes(self):
        self.git("config", "core.autocrlf", "true")
        data = b"first\r\nsecond\r\n"
        (self.repo / "file.txt").write_bytes(data)
        report = self.git("check-attr", "-z", "text", "eol", "--", "file.txt")
        self.assertEqual(report, b"file.txt\0text\0unspecified\0file.txt\0eol\0unspecified\0")
        self.git("add", "--", "file.txt")
        self.assertEqual(self.git("show", ":file.txt"), b"first\nsecond\n")
        raw_oid = self.git("hash-object", "--no-filters", "--stdin", data=data)
        converted_oid = self.git("hash-object", "--path=file.txt", "--stdin", data=data)
        self.assertNotEqual(raw_oid, converted_oid)

    def test_global_attributes_apply_without_repository_attribute_files(self):
        attributes = self.root / "global-attributes"
        attributes.write_text("file.txt -text\n", encoding="utf-8")
        (self.root / "global-config").write_text(
            "[core]\n\tattributesFile = " + str(attributes) + "\n", encoding="utf-8"
        )
        self.assertFalse((self.repo / ".gitattributes").exists())
        self.assertEqual(self.git("check-attr", "-z", "text", "--", "file.txt"),
                         b"file.txt\0text\0unset\0")

    def test_default_xdg_attributes_apply_without_global_configuration(self):
        attributes = self.root / "xdg/git/attributes"
        attributes.parent.mkdir(parents=True)
        attributes.write_text("file.txt -text\n", encoding="utf-8")
        self.assertFalse((self.root / "global-config").exists())
        self.assertEqual(self.git("check-attr", "-z", "text", "--", "file.txt"),
                         b"file.txt\0text\0unset\0")

    def test_no_filters_hashes_raw_bytes_without_running_clean_filter(self):
        marker = self.root / "filter-ran"
        helper = self.root / "filter"
        helper.write_text("#!/bin/sh\nprintf called > \"$ARP_FILTER_MARKER\"\ncat\n", encoding="utf-8")
        helper.chmod(0o700)
        self.env["ARP_FILTER_MARKER"] = str(marker)
        self.git("config", "filter.probe.clean", str(helper))
        (self.repo / ".gitattributes").write_text("file.txt filter=probe\n", encoding="utf-8")
        data = b"first\r\nsecond\r\n"
        raw_oid = self.git("hash-object", "--no-filters", "--stdin", data=data)
        self.assertFalse(marker.exists())
        filtered_oid = self.git("hash-object", "--path=file.txt", "--stdin", data=data)
        self.assertTrue(marker.is_file())
        self.assertEqual(raw_oid, filtered_oid)


if __name__ == "__main__":
    unittest.main()
