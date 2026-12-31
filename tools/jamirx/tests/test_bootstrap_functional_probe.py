import io
import os
import threading
import unittest
from types import SimpleNamespace
from unittest.mock import patch

import bootstrap_functional_probe as probe


VALID_REQUEST = {"version": 1, "operation": "synthetic_probe"}


class BootstrapFunctionalProbeTests(unittest.TestCase):
    def test_positive_child_checks_argv_environment_fd_and_cancel(self):
        report = probe.run_probe(VALID_REQUEST)

        self.assertEqual(report["positive_control"], "synthetic_child_started")
        self.assertEqual(report["argv"], ["-c", str(report["sentinel_fd"])])
        self.assertEqual(report["env"], {"PATH": "/usr/bin:/bin", "LC_ALL": "C"})
        self.assertFalse(report["sentinel_inherited"])
        self.assertEqual(report["cancel_effect"], "synthetic_child_stopped")
        self.assertEqual(report["child_exit"], 0)
        self.assertTrue(report["own_group_gone"])

    def test_invalid_shapes_are_rejected_before_child_creation(self):
        invalid_requests = (
            {"version": 1, "operation": "synthetic_probe", "path": "/tmp/x"},
            {"version": 1},
            {"version": True, "operation": "synthetic_probe"},
            {"version": 2, "operation": "synthetic_probe"},
            {"version": 1, "operation": "shell"},
        )
        with patch.object(probe.subprocess, "Popen") as popen:
            for request in invalid_requests:
                with self.subTest(request=request):
                    with self.assertRaises(probe.ProbeError):
                        probe.run_probe(request)
            popen.assert_not_called()

    def test_pre_cancelled_request_is_rejected_before_child_creation(self):
        cancellation = threading.Event()
        cancellation.set()

        with patch.object(probe.subprocess, "Popen") as popen:
            with self.assertRaisesRegex(probe.ProbeError, "cancelada"):
                probe.run_probe(VALID_REQUEST, cancellation)
            popen.assert_not_called()

    def test_cli_rejects_arguments_before_reading_or_spawning(self):
        with patch.object(probe, "_read_request", side_effect=AssertionError("read")), \
                patch.object(probe.subprocess, "Popen") as popen, \
                patch.object(probe.sys, "stderr", new=io.StringIO()):
            self.assertEqual(probe.main(["extra"]), 2)
            popen.assert_not_called()

    def test_request_reader_caps_input(self):
        stream = io.TextIOWrapper(io.BytesIO(b" " * (probe.MAX_REQUEST_BYTES + 1)))
        with self.assertRaisesRegex(probe.ProbeError, "limite"):
            probe._read_request(stream)

    def test_partial_child_line_obeys_deadline(self):
        read_fd, write_fd = os.pipe()
        stdout = os.fdopen(read_fd, "rb", buffering=0)
        os.write(write_fd, b'{"kind":')
        # Keep the pipe open past the deadline, then close it so a regression
        # in buffered readline cannot hang the test indefinitely.
        release = threading.Timer(0.3, os.close, args=(write_fd,))
        release.start()
        try:
            with self.assertRaisesRegex(probe.ProbeError, "tempo limite"):
                probe._read_line(SimpleNamespace(stdout=stdout), 0.02)
        finally:
            stdout.close()
            release.join()

    def test_partial_request_obeys_deadline(self):
        read_fd, write_fd = os.pipe()
        stream = io.TextIOWrapper(os.fdopen(read_fd, "rb", buffering=0))
        os.write(write_fd, b'{"version":1')
        release = threading.Timer(0.3, os.close, args=(write_fd,))
        release.start()
        try:
            with patch.object(probe, "REQUEST_TIMEOUT_SECONDS", 0.02):
                with self.assertRaisesRegex(probe.ProbeError, "tempo limite"):
                    probe._read_request(stream)
        finally:
            stream.close()
            release.join()

    def test_cleanup_checks_group_without_signalling_reaped_pid(self):
        process = SimpleNamespace(pid=4321, poll=lambda: 0, wait=lambda timeout: 0)
        with patch.object(probe.os, "killpg") as killpg, \
                patch.object(probe, "_confirm_group_gone") as confirm, \
                patch.object(probe, "_read_stderr", return_value=""):
            probe._stop_own_child(process)
        killpg.assert_not_called()
        confirm.assert_called_once_with(4321)

    def test_cleanup_signals_live_owned_group_and_reports_residue(self):
        process = SimpleNamespace(pid=4321, poll=lambda: None, wait=lambda timeout: 0)
        with patch.object(probe.os, "killpg") as killpg, \
                patch.object(probe, "_confirm_group_gone",
                             side_effect=probe.ProbeError("grupo ainda presente")), \
                patch.object(probe, "_read_stderr", return_value=""):
            with self.assertRaisesRegex(probe.ProbeError, "grupo ainda presente"):
                probe._stop_own_child(process)
        killpg.assert_called_once_with(4321, probe.signal.SIGKILL)

    def test_original_and_cleanup_failures_are_both_reported(self):
        fake_process = SimpleNamespace(stdin=None, stdout=None, stderr=None)
        with patch.object(probe.subprocess, "Popen", return_value=fake_process), \
                patch.object(probe, "_read_line", side_effect=probe.ProbeError("resposta parcial")), \
                patch.object(probe, "_stop_own_child",
                             side_effect=probe.ProbeError("grupo residual")):
            with self.assertRaisesRegex(probe.ProbeError,
                                        "resposta parcial.*limpeza incerta: grupo residual") as caught:
                probe.run_probe(VALID_REQUEST)
        self.assertIsInstance(caught.exception.__cause__, probe.ProbeError)


if __name__ == "__main__":
    unittest.main()
