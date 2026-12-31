#!/usr/bin/env python3
"""Offline regressions: fresh image geometry and the installed kernel UAPI."""
import importlib.util
import json
import os
from pathlib import Path
import struct
import subprocess
import tempfile
import unittest
from unittest import mock

spec = importlib.util.spec_from_file_location('verity_probe', Path(__file__).with_name('ai-fsverity-probe.py'))
probe = importlib.util.module_from_spec(spec)
spec.loader.exec_module(probe)


class FsVerityProbeTests(unittest.TestCase):
    def test_successful_loop_delete_with_attached_backing_is_cleanup_failure(self):
        with mock.patch.object(probe, 'backing_matches', return_value=True), \
                mock.patch.object(probe, 'run', return_value=''), \
                mock.patch.object(probe.time, 'sleep'):
            with self.assertRaisesRegex(RuntimeError, 'remains attached'):
                probe.delete_verified_loop('/dev/loop-fixture', Path('/private/fixture.ext4'))

    def test_changed_loop_backing_is_never_unmounted_or_deleted(self):
        with mock.patch.object(probe, 'backing_matches', return_value=False), \
                mock.patch.object(probe, 'run') as command:
            probe.unmount_verified_loop('/dev/loop-fixture', Path('/private/fixture.ext4'))
            probe.delete_verified_loop('/dev/loop-fixture', Path('/private/fixture.ext4'))
            command.assert_not_called()

    def test_input_refusals_never_reach_enable_or_leak_descriptors(self):
        with tempfile.TemporaryDirectory(prefix='arp-ai-verity-inputs-') as directory:
            cases = []
            with mock.patch.object(probe.fcntl, 'ioctl', side_effect=RuntimeError('Unexpected ioctl')) as ioctl:
                probe.input_refusals(Path(directory), cases)
                ioctl.assert_not_called()
            self.assertEqual(len(cases), 7)
            self.assertEqual(list(Path(directory).iterdir()), [])

    def test_cancel_and_timeout_collect_synthetic_native_child(self):
        with tempfile.TemporaryDirectory(prefix='arp-ai-verity-child-') as directory:
            binary = Path(directory) / 'fixture'
            probe.run(['/usr/bin/cc', '-O2', '-x', 'c', '-', '-o', str(binary)], data=probe.SOURCE)
            before = len(os.listdir('/proc/self/fd'))
            fd = os.open(binary, os.O_RDONLY)
            try:
                probe.stalled_child(fd, 'cancel-child')
                probe.stalled_child(fd, 'timeout-child')
            finally:
                os.close(fd)
            self.assertEqual(len(os.listdir('/proc/self/fd')), before)

    def test_image_block_size_matches_enable_argument(self):
        with tempfile.TemporaryDirectory(prefix='arp-ai-verity-regression-') as directory:
            image = Path(directory) / 'new.ext4'
            with image.open('xb') as output:
                output.truncate(probe.IMAGE_BYTES)
            probe.format_image(image)
            metadata = subprocess.run(['dumpe2fs', '-h', str(image)], check=True,
                                      capture_output=True, text=True, env={'LC_ALL': 'C'})
            fields = dict(line.split(':', 1) for line in metadata.stdout.splitlines() if ':' in line)
            self.assertIn('verity', fields['Filesystem features'].split())
            block_size = int(fields['Block size'])
            requested = struct.unpack('=IIIIQIIQ11Q', probe.enable_argument())[2]
            self.assertEqual(block_size, requested)
            self.assertLessEqual(requested, os.sysconf('SC_PAGE_SIZE'))

    def test_ioctl_layout_matches_installed_linux_headers(self):
        source = '''#include <stdio.h>
#include <linux/fsverity.h>
int main(void) {
 printf("[%lu,%lu,%zu]", (unsigned long)FS_IOC_ENABLE_VERITY,
        (unsigned long)FS_IOC_MEASURE_VERITY, sizeof(struct fsverity_enable_arg));
 return 0;
}'''
        with tempfile.TemporaryDirectory(prefix='arp-ai-verity-uapi-') as directory:
            binary = Path(directory) / 'uapi'
            subprocess.run(['/usr/bin/cc', '-x', 'c', '-', '-o', str(binary)],
                           input=source, text=True, check=True, capture_output=True)
            result = subprocess.run([str(binary)], check=True, capture_output=True, text=True)
            self.assertEqual(json.loads(result.stdout),
                             [probe.ENABLE, probe.MEASURE, len(probe.enable_argument())])


if __name__ == '__main__':
    unittest.main()
