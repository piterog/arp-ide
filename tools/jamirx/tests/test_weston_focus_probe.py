import signal
import subprocess
import unittest
from unittest.mock import call, patch

import weston_focus_probe as probe


class FocusProbeTest(unittest.TestCase):
    def setUp(self):
        self.process = self.enterContext(patch.object(probe.subprocess, "Popen")).return_value
        self.process.pid = 42
        self.process.returncode = None
        self.killpg = self.enterContext(patch.object(probe.os, "killpg"))

    def prepare_main(self):
        self.enterContext(patch.object(probe.sys, "argv", ["probe"]))
        self.enterContext(patch.object(probe, "mkdtemp", return_value="/tmp/focus-test"))
        self.remove = self.enterContext(patch.object(probe.shutil, "rmtree"))
        self.stderr = self.enterContext(patch.object(probe.sys, "stderr"))

    def test_remove_only_after_both_groups_disappear(self):
        self.prepare_main()
        self.process.wait.return_value = 0
        self.killpg.side_effect = ProcessLookupError
        self.assertEqual(probe.main(), 0)
        self.assertEqual(self.killpg.call_count, 2)
        self.remove.assert_called_once_with("/tmp/focus-test")

    def test_preserve_on_subprocess_failure(self):
        self.prepare_main()
        self.process.wait.side_effect = [0, 1]
        self.killpg.side_effect = ProcessLookupError
        self.assertEqual(probe.main(), 1)
        self.remove.assert_not_called()
        self.assertIn("/tmp/focus-test", str(self.stderr.write.call_args_list))

    def test_preserve_when_group_remains_after_reaping(self):
        self.prepare_main()
        self.process.wait.return_value = 0
        with patch.object(probe.time, "monotonic", side_effect=[0, 2]):
            self.assertEqual(probe.main(), 1)
        self.remove.assert_not_called()
        self.killpg.assert_called_once_with(42, 0)
        self.assertIn("/tmp/focus-test", str(self.stderr.write.call_args_list))

    def test_interrupt_after_reaping_does_not_signal_group(self):
        self.process.returncode = 0
        self.process.wait.side_effect = [KeyboardInterrupt(), 0]
        self.killpg.side_effect = ProcessLookupError
        with self.assertRaises(KeyboardInterrupt):
            probe.run_step(["/usr/bin/cc"], "/tmp", 15)
        self.killpg.assert_called_once_with(42, 0)

    def test_extra_argument_rejected_before_compilation(self):
        with patch.object(probe.sys, "argv", ["probe", "extra"]), patch.object(probe.sys, "stderr"):
            self.assertEqual(probe.main(), 1)
        probe.subprocess.Popen.assert_not_called()

    def test_timeout_and_interrupt(self):
        for failure in (subprocess.TimeoutExpired("cc", 15), KeyboardInterrupt()):
            with self.subTest(failure=failure):
                self.process.wait.reset_mock()
                self.killpg.reset_mock()
                self.process.wait.side_effect = [failure, -9]
                self.killpg.side_effect = [None, ProcessLookupError]
                with self.assertRaises(type(failure)):
                    probe.run_step(["/usr/bin/cc"], "/tmp", 15)
                self.assertEqual(self.process.wait.call_args_list, [call(timeout=15), call(timeout=2)])
                self.assertEqual(self.killpg.call_args_list, [call(42, signal.SIGKILL), call(42, 0)])

    def test_group_still_present_blocks_success(self):
        self.process.wait.return_value = 0
        with patch.object(probe.time, "monotonic", side_effect=[0, 2]):
            with self.assertRaisesRegex(RuntimeError, "Grupo ainda presente"):
                probe.run_step(["/usr/bin/cc"], "/tmp", 15)

    def test_unconfirmed_reaping_blocks_success(self):
        self.process.wait.side_effect = [
            KeyboardInterrupt(), subprocess.TimeoutExpired("cc", 2)
        ]
        with self.assertRaises(subprocess.TimeoutExpired):
            probe.run_step(["/usr/bin/cc"], "/tmp", 15)

    def test_each_step_uses_own_session(self):
        self.process.wait.return_value = 0
        self.killpg.side_effect = ProcessLookupError
        probe.run_step(["/usr/bin/cc"], "/tmp", 15)
        self.assertTrue(probe.subprocess.Popen.call_args.kwargs["start_new_session"])
        self.killpg.assert_called_once_with(42, 0)
