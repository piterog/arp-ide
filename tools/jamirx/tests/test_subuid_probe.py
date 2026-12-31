import signal
import subprocess
import unittest
from unittest.mock import Mock, call, patch

import subuid_probe


class ProbeCleanupTests(unittest.TestCase):
    def setUp(self):
        self.child = Mock(spec=subprocess.Popen)
        self.child.pid = 12345
        self.timeout = subprocess.TimeoutExpired("probe", 10)
        self.child.wait.side_effect = [self.timeout, -signal.SIGKILL]
        signal_patch = patch.object(subuid_probe.os, "killpg")
        self.killpg = signal_patch.start()
        self.addCleanup(signal_patch.stop)

    def test_timeout_after_confirmed_cleanup(self):
        self.killpg.side_effect = [None, ProcessLookupError()]
        with self.assertRaises(subprocess.TimeoutExpired):
            subuid_probe.wait_for_probe(self.child)
        self.assertEqual(self.child.wait.call_args_list, [call(timeout=10), call(timeout=2)])
        self.assertEqual(self.killpg.call_args_list, [
            call(self.child.pid, signal.SIGKILL), call(self.child.pid, 0),
        ])

    def test_interruption_after_group_already_exited(self):
        self.child.wait.side_effect = [KeyboardInterrupt(), 0]
        self.killpg.side_effect = ProcessLookupError()
        with self.assertRaises(KeyboardInterrupt):
            subuid_probe.wait_for_probe(self.child)
        self.child.wait.assert_called_with(timeout=2)
        self.killpg.assert_called_with(self.child.pid, 0)

    def test_residual_group_after_timeout(self):
        self.killpg.return_value = None
        with self.assertRaisesRegex(RuntimeError, "grupo da sonda ainda existe"):
            subuid_probe.wait_for_probe(self.child)
        self.killpg.assert_called_with(self.child.pid, 0)

    def test_residual_group_after_successful_child(self):
        self.child.wait.side_effect = [0]
        self.killpg.return_value = None
        with self.assertRaisesRegex(RuntimeError, "grupo da sonda ainda existe"):
            subuid_probe.wait_for_probe(self.child)
        self.killpg.assert_called_once_with(self.child.pid, 0)

    def test_group_check_denied(self):
        self.killpg.side_effect = [None, PermissionError()]
        with self.assertRaisesRegex(RuntimeError, "não foi possível verificar"):
            subuid_probe.wait_for_probe(self.child)

    def test_signal_denied_still_waits_for_child(self):
        self.killpg.side_effect = [PermissionError(), ProcessLookupError()]
        with self.assertRaises(PermissionError):
            subuid_probe.wait_for_probe(self.child)
        self.child.wait.assert_called_with(timeout=2)
        self.killpg.assert_called_with(self.child.pid, 0)

    def test_cleanup_timeout(self):
        self.child.wait.side_effect = [self.timeout, subprocess.TimeoutExpired("probe", 2)]
        with self.assertRaisesRegex(RuntimeError, "encerramento não confirmado"):
            subuid_probe.wait_for_probe(self.child)
        self.assertEqual(self.child.wait.call_args_list, [call(timeout=10), call(timeout=2)])
