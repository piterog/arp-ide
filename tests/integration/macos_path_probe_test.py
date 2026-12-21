"""Provas locais em diretórios descartáveis; não validam a segurança do produto."""

import os
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts" / "poc"))
from macos_path_probe import open_fixture_file


class DescriptorProbeTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="arp-path-probe-")
        self.addCleanup(self.temp.cleanup)
        self.base = Path(self.temp.name)
        self.root = self.base / "root"
        self.root.mkdir()
        self.outside = self.base / "outside"
        self.outside.mkdir()
        self.root_fd = os.open(self.root, os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC)
        self.addCleanup(os.close, self.root_fd)

    def test_regular_file_is_read_through_descriptors(self):
        (self.root / "nested").mkdir()
        (self.root / "nested" / "fixture.txt").write_bytes(b"fixture")
        fd = open_fixture_file(self.root_fd, "nested/fixture.txt")
        try:
            self.assertEqual(os.read(fd, 32), b"fixture")
        finally:
            os.close(fd)

    def test_rejects_absolute_parent_empty_and_dot_components(self):
        for path in ("", "/etc/passwd", "../outside", "a/../b", "./a", "a//b", "a/\0"):
            with self.subTest(path=path), self.assertRaises(ValueError):
                open_fixture_file(self.root_fd, path)

    def test_rejects_symlinks_in_intermediate_and_final_components(self):
        (self.outside / "sentinel").write_bytes(b"outside")
        (self.root / "link-dir").symlink_to(self.outside, target_is_directory=True)
        (self.root / "link-file").symlink_to(self.outside / "sentinel")
        for path in ("link-dir/sentinel", "link-file"):
            with self.subTest(path=path), self.assertRaises(OSError):
                open_fixture_file(self.root_fd, path)

    def test_rejects_fifo_without_waiting_for_writer(self):
        os.mkfifo(self.root / "pipe")
        with self.assertRaises(OSError):
            open_fixture_file(self.root_fd, "pipe")

    def test_hardlink_can_expose_inode_also_named_outside(self):
        sentinel = self.outside / "sentinel"
        sentinel.write_bytes(b"hardlink")
        os.link(sentinel, self.root / "hardlink")
        fd = open_fixture_file(self.root_fd, "hardlink")
        try:
            self.assertEqual(os.read(fd, 32), b"hardlink")
        finally:
            os.close(fd)

    def test_open_directory_remains_accessible_after_move_outside_root(self):
        folder = self.root / "moving"
        folder.mkdir()
        (folder / "sentinel").write_bytes(b"moved")
        folder_fd = os.open(
            "moving", os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=self.root_fd
        )
        try:
            os.rename(folder, self.outside / "moved")
            fd = os.open("sentinel", os.O_RDONLY | os.O_NOFOLLOW, dir_fd=folder_fd)
            try:
                self.assertEqual(os.read(fd, 32), b"moved")
            finally:
                os.close(fd)
        finally:
            os.close(folder_fd)


if __name__ == "__main__":
    unittest.main()
