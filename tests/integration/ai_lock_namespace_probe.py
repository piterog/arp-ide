"""Probe Linux abstract socket contention; this is not an ArP lock implementation."""

import errno
import os
import socket
import subprocess
import sys
import unittest
import uuid


def try_bind(name):
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as listener:
        try:
            listener.bind("\0" + name)
        except OSError as error:
            if error.errno == errno.EADDRINUSE:
                return 2
            raise
        return 0


class AbstractSocketLockProbe(unittest.TestCase):
    def setUp(self):
        self.name = f"arp-test-{os.getuid()}-{uuid.uuid4().hex}"
        self.listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.addCleanup(self.listener.close)
        self.listener.bind("\0" + self.name)

    def child(self, isolate):
        prefix = ["unshare", "--user", "--map-root-user", "--net"] if isolate else []
        return subprocess.run(
            prefix + [sys.executable, __file__, "--bind", self.name],
            capture_output=True,
            text=True,
            timeout=10,
            check=False,
        )

    def test_same_network_namespace_contends(self):
        result = self.child(False)
        self.assertEqual(result.returncode, 2, result.stderr)

    def test_separate_network_namespace_does_not_contend(self):
        result = self.child(True)
        self.assertEqual(result.returncode, 0, result.stderr)


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--bind":
        sys.exit(try_bind(sys.argv[2]))
    unittest.main()
