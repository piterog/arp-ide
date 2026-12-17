"""Contract tests for the controlled process measurement and result validator."""

from __future__ import annotations

import os
import tempfile
import signal
import subprocess
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts" / "poc"))

import validate  # noqa: E402  (implemented in T030)

try:
    import measure  # noqa: E402  (implemented in T031)
except ModuleNotFoundError as error:
    if error.name != "measure":
        raise
    measure = None


@unittest.skipIf(measure is None, "process collector will be implemented in T031")
class ProcessMeasurementTests(unittest.TestCase):
    def setUp(self) -> None:
        child_code = "import time; time.sleep(30)"
        parent_code = (
            "import subprocess, sys, time; "
            f"child = subprocess.Popen([sys.executable, '-c', {child_code!r}]); "
            "print(child.pid, flush=True); time.sleep(30)"
        )
        self.process = subprocess.Popen(
            [sys.executable, "-c", parent_code],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            start_new_session=True,
        )
        assert self.process.stdout is not None
        line = self.process.stdout.readline().strip()
        self.assertTrue(line.isdecimal(), "controlled child must report its PID")
        self.child_pid = int(line)

    def tearDown(self) -> None:
        if self.process.poll() is None:
            os.killpg(self.process.pid, signal.SIGTERM)
            try:
                self.process.wait(timeout=2)
            except subprocess.TimeoutExpired:
                os.killpg(self.process.pid, signal.SIGKILL)
                self.process.wait(timeout=2)
        if self.process.stdout:
            self.process.stdout.close()
        if self.process.stderr:
            self.process.stderr.close()

    def test_process_tree_keeps_root_identity_and_controlled_child(self) -> None:
        tree = measure.collect_process_tree(self.process.pid)

        self.assertEqual(tree["rootPid"], self.process.pid)
        processes = {entry["pid"]: entry for entry in tree["processes"]}
        self.assertIn(self.process.pid, processes)
        self.assertIn(self.child_pid, processes)
        self.assertEqual(processes[self.child_pid]["ppid"], self.process.pid)
        if tree["windowCount"] is None:
            self.assertTrue(tree["unavailable"].get("windowCount"))
        else:
            self.assertGreaterEqual(tree["windowCount"], 0)

    def test_memory_units_keep_pss_and_rss_distinct(self) -> None:
        tree = measure.collect_process_tree(self.process.pid)

        for process in tree["processes"]:
            measurements = {item["name"]: item for item in process["measurements"]}
            self.assertIn("rss", measurements)
            for name in ("rss", "pss"):
                if name in measurements:
                    self.assertEqual(measurements[name]["unit"], "bytes")
                    self.assertGreaterEqual(measurements[name]["value"], 0)
            if "pss" not in measurements:
                self.assertTrue(process["unavailable"].get("pss"))

        sample = measure.sample_process_tree(self.process.pid, interval_seconds=0.05)
        self.assertGreater(sample["sampleIntervalSeconds"], 0)
        self.assertGreaterEqual(sample["cpuSecondsDelta"], 0)
        self.assertGreaterEqual(sample["cpuPercentOneCore"], 0)

    def test_missing_pid_is_unavailable_not_a_zero_measurement(self) -> None:
        with self.assertRaises(measure.MeasurementUnavailable):
            measure.collect_process_tree(2**30 + os.getpid())

    def test_controlled_command_samples_and_reaps_only_its_child_group(self) -> None:
        command = [
            sys.executable,
            "-c",
            "import os,time; child=os.fork(); time.sleep(30) if child else time.sleep(30)",
        ]
        result = measure.collect_controlled_command(
            command,
            duration_seconds=0.4,
            sample_interval=0.05,
            cwd=ROOT,
        )

        self.assertTrue(result["cleanupSucceeded"])
        self.assertGreaterEqual(len(result["samples"]), 1)
        self.assertTrue(
            any(len(sample["processes"]) >= 2 for sample in result["samples"]),
            "one sample must include the controlled child process",
        )


class ResultClassificationTests(unittest.TestCase):
    # The archived PoC inventory was redacted after its original fingerprint was
    # recorded. Classify the real results against a portable, fixed test inventory.
    environment = Path(__file__).with_name("environment.fixture.json")

    def test_rejects_changed_inventory_even_with_a_well_formed_fingerprint(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            changed = Path(folder) / "environment.json"
            changed.write_text(self.environment.read_text().replace("integration-test", "changed"))
            with self.assertRaisesRegex(validate.ValidationInputError, "Fingerprint"):
                validate.aggregate(
                    ROOT / "fixtures/manifest.json", ROOT / "docs/poc/evidence", changed
                )

    def test_partial_markdown_keeps_exploratory_failures_and_owner_gate(self) -> None:
        report, _ = validate.aggregate(
            ROOT / "fixtures/manifest.json",
            ROOT / "docs/poc/evidence",
            self.environment,
        )
        rendered = validate.render_markdown(report, Path("results.json"))

        self.assertIn("24 falharam", rendered)
        self.assertIn("Falhas exploratory continuam visíveis", rendered)
        self.assertIn("decisão final aguarda o proprietário", rendered)
        self.assertIn("não é o aceite final da PoC", rendered)

    def test_supplemental_runs_and_limits_are_reported_without_merging_matrix_attempts(self) -> None:
        report, _ = validate.aggregate(
            ROOT / "fixtures/manifest.json",
            ROOT / "docs/poc/evidence",
            self.environment,
            ROOT / "docs/poc/supplemental-evidence.json",
        )
        rendered = validate.render_markdown(report, Path("results.json"))
        offline = report["supplementalEvidence"][0]

        self.assertEqual(report["summary"]["total"], 112)
        self.assertEqual(offline["state"], "partial")
        self.assertIn("6 not_run originais permanecem preservados", offline["summary"])
        self.assertIn("Consolidação complementar da PoC", rendered)
        self.assertIn("offline/us2-offline-laravel11-retry.json", rendered)
        self.assertIn("T050 e ADRs 012/013 foram aceitas pelo proprietário", rendered)
        self.assertIn("G05.5 foi aceita", rendered)

    def test_instrumented_operation_latency_is_repeated_in_seconds(self) -> None:
        calls = 0

        def operation() -> None:
            nonlocal calls
            calls += 1

        measured = measure.measure_latency(operation, repetitions=3)

        self.assertEqual(calls, 3)
        self.assertEqual(len(measured["samples"]), 3)
        self.assertTrue(all(sample["unit"] == "s" for sample in measured["samples"]))
        self.assertLessEqual(measured["minSeconds"], measured["medianSeconds"])
        self.assertLessEqual(measured["medianSeconds"], measured["maxSeconds"])

    def test_secret_shaped_values_are_redacted_before_report(self) -> None:
        result = validate.redact_value(
            {
                "message": "PASSWORD='fake-value' Bearer abc.def https://user:pass@example.test",
                "apiKey": "not-for-report",
            }
        )

        serialized = str(result)
        for value in ("fake-value", "abc.def", "user:pass", "not-for-report"):
            self.assertNotIn(value, serialized)

    def test_exploratory_failure_stays_visible_without_blocking(self) -> None:
        result = {
            "status": "failed",
            "classification": "exploratory",
            "securityIncident": False,
        }

        self.assertFalse(validate.blocks_recommendation([result]))
        self.assertEqual(validate.exit_code([result]), 0)
        self.assertEqual(result["status"], "failed")

    def test_required_failure_and_any_security_incident_block(self) -> None:
        required_failure = {
            "status": "failed",
            "classification": "required",
            "securityIncident": False,
        }
        exploratory_incident = {
            "status": "failed",
            "classification": "exploratory",
            "securityIncident": True,
        }

        self.assertTrue(validate.blocks_recommendation([required_failure]))
        self.assertTrue(validate.blocks_recommendation([exploratory_incident]))
        self.assertEqual(validate.exit_code([required_failure]), 1)
        self.assertEqual(validate.exit_code([exploratory_incident]), 1)

    def test_not_run_returns_incomplete_exit_code_even_when_required(self) -> None:
        result = {
            "status": "not_run",
            "classification": "required",
            "securityIncident": False,
        }

        self.assertTrue(validate.blocks_recommendation([result]))
        self.assertEqual(validate.exit_code([result]), 2)


if __name__ == "__main__":
    unittest.main()
