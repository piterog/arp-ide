#!/usr/bin/env python3
"""Collect process-tree measurements for controlled PoC sessions on Linux."""

from __future__ import annotations

import argparse
import json
import math
import os
import shutil
import signal
import statistics
import subprocess
import sys
import tempfile
import time
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Callable
from uuid import uuid4

ROOT = Path(__file__).resolve().parents[2]
SCENARIOS = (
    "no-project-cold",
    "no-project-warm",
    "project-cold",
    "project-warm",
    "idle",
    "editing",
    "search",
    "two-windows",
    "closing",
)
INTERACTIVE_SCENARIOS = {"project-cold", "project-warm", "editing", "search", "two-windows", "closing"}


class MeasurementUnavailable(RuntimeError):
    """A requested process or metric is not available; never substitute zero."""


def _read_process(pid: int) -> dict[str, int]:
    try:
        stat = Path(f"/proc/{pid}/stat").read_text(encoding="ascii")
        status = Path(f"/proc/{pid}/status").read_text(encoding="ascii")
    except FileNotFoundError as error:
        raise MeasurementUnavailable(f"process {pid} exited during collection") from error
    except PermissionError as error:
        raise MeasurementUnavailable(f"process {pid} is not readable") from error
    close = stat.rfind(")")
    if close < 0:
        raise MeasurementUnavailable(f"process {pid} has invalid procfs identity")
    fields = stat[close + 2 :].split()
    try:
        ppid = int(fields[1])
        utime = int(fields[11])
        stime = int(fields[12])
        start_ticks = int(fields[19])
        uid_line = next(line for line in status.splitlines() if line.startswith("Uid:"))
        uid = int(uid_line.split()[1])
    except (IndexError, StopIteration, ValueError) as error:
        raise MeasurementUnavailable(f"process {pid} has incomplete procfs identity") from error
    return {
        "pid": pid,
        "ppid": ppid,
        "startTicks": start_ticks,
        "uid": uid,
        "cpuTicks": utime + stime,
    }


def _process_memory(pid: int) -> tuple[list[dict[str, Any]], dict[str, str]]:
    measurements: list[dict[str, Any]] = []
    unavailable: dict[str, str] = {}
    try:
        status = Path(f"/proc/{pid}/status").read_text(encoding="ascii")
        rss_line = next(line for line in status.splitlines() if line.startswith("VmRSS:"))
        rss_kib = int(rss_line.split()[1])
        measurements.append({"name": "rss", "value": rss_kib * 1024, "unit": "bytes"})
    except (FileNotFoundError, PermissionError, StopIteration, ValueError) as error:
        unavailable["rss"] = "process disappeared" if isinstance(error, FileNotFoundError) else "RSS unavailable"

    try:
        rollup = Path(f"/proc/{pid}/smaps_rollup").read_text(encoding="ascii")
        pss_line = next(line for line in rollup.splitlines() if line.startswith("Pss:"))
        pss_kib = int(pss_line.split()[1])
        measurements.append({"name": "pss", "value": pss_kib * 1024, "unit": "bytes"})
    except (FileNotFoundError, PermissionError, StopIteration, ValueError) as error:
        if isinstance(error, FileNotFoundError):
            reason = "process disappeared or kernel does not expose smaps_rollup"
        elif isinstance(error, PermissionError):
            reason = "permission denied reading smaps_rollup"
        else:
            reason = "PSS unavailable in smaps_rollup"
        unavailable["pss"] = reason
    return measurements, unavailable


def _owned_window_count(process_ids: set[int]) -> int | None:
    wmctrl = shutil.which("wmctrl")
    if wmctrl is None:
        return None
    try:
        result = subprocess.run(
            [wmctrl, "-lp"],
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
            timeout=1,
            check=False,
        )
    except (OSError, subprocess.TimeoutExpired):
        return None
    if result.returncode != 0:
        return None
    count = 0
    for line in result.stdout.splitlines():
        fields = line.split(maxsplit=3)
        if len(fields) >= 3 and fields[2].isdecimal() and int(fields[2]) in process_ids:
            count += 1
    return count


def _scan_processes() -> dict[int, dict[str, int]]:
    found: dict[int, dict[str, int]] = {}
    for entry in Path("/proc").iterdir():
        if not entry.name.isdecimal():
            continue
        pid = int(entry.name)
        try:
            record = _read_process(pid)
        except (MeasurementUnavailable, OSError):
            continue
        if record["uid"] == os.getuid():
            found[pid] = record
    return found


def collect_process_tree(root_pid: int) -> dict[str, Any]:
    """Snapshot a same-user process tree without recording command arguments."""
    if isinstance(root_pid, bool) or not isinstance(root_pid, int) or root_pid <= 0:
        raise MeasurementUnavailable("root PID must be a positive integer")
    processes = _scan_processes()
    root = processes.get(root_pid)
    if root is None:
        raise MeasurementUnavailable(f"root process {root_pid} is unavailable")
    if root["uid"] != os.getuid():
        raise MeasurementUnavailable("root process belongs to another user")

    by_parent: dict[int, list[int]] = {}
    for pid, process in processes.items():
        by_parent.setdefault(process["ppid"], []).append(pid)
    selected = {root_pid}
    pending = [root_pid]
    while pending:
        parent = pending.pop()
        for child in by_parent.get(parent, []):
            if child not in selected:
                selected.add(child)
                pending.append(child)

    ticks_per_second = os.sysconf("SC_CLK_TCK")
    entries: list[dict[str, Any]] = []
    for pid in sorted(selected):
        process = processes[pid]
        try:
            current = _read_process(pid)
            if current["startTicks"] != process["startTicks"]:
                raise MeasurementUnavailable("PID identity changed during collection")
            measurements, unavailable = _process_memory(pid)
            confirmed = _read_process(pid)
            if confirmed["startTicks"] != process["startTicks"]:
                raise MeasurementUnavailable("PID identity changed during memory collection")
            process = confirmed
        except MeasurementUnavailable:
            if pid == root_pid:
                raise
            continue
        measurements.append(
            {"name": "cpu_seconds", "value": process["cpuTicks"] / ticks_per_second, "unit": "s"}
        )
        entries.append(
            {
                "pid": pid,
                "ppid": process["ppid"],
                "startTicks": process["startTicks"],
                "measurements": measurements,
                "unavailable": unavailable,
            }
        )

    aggregates: list[dict[str, Any]] = []
    aggregate_unavailable: dict[str, str] = {}
    for name, aggregate_name, unit in (
        ("rss", "rss_sum", "bytes"),
        ("pss", "pss_sum", "bytes"),
        ("cpu_seconds", "cpu_seconds_sum", "s"),
    ):
        values = [
            next((metric["value"] for metric in entry["measurements"] if metric["name"] == name), None)
            for entry in entries
        ]
        if any(value is None for value in values):
            aggregate_unavailable[aggregate_name] = f"{name} missing for one or more processes"
            continue
        aggregates.append(
            {"name": aggregate_name, "value": sum(values), "unit": unit}
        )

    window_count = _owned_window_count(selected)
    if window_count is None:
        aggregate_unavailable["windowCount"] = "wmctrl window inventory is unavailable"

    return {
        "rootPid": root_pid,
        "capturedAt": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "processes": entries,
        "aggregates": aggregates,
        "unavailable": aggregate_unavailable,
        "windowCount": window_count,
        "rssNote": "rss_sum can double-count shared pages; compare PSS when complete.",
    }


def sample_process_tree(root_pid: int, interval_seconds: float = 1.0) -> dict[str, Any]:
    """Take two snapshots and report CPU time delta and one-core utilization."""
    if not math.isfinite(interval_seconds) or not 0.05 <= interval_seconds <= 60:
        raise ValueError("sample interval must be from 0.05 through 60 seconds")
    before = collect_process_tree(root_pid)
    before_at = time.monotonic()
    time.sleep(interval_seconds)
    after_at = time.monotonic()
    after = collect_process_tree(root_pid)

    previous = {
        (process["pid"], process["startTicks"]): next(
            metric["value"]
            for metric in process["measurements"]
            if metric["name"] == "cpu_seconds"
        )
        for process in before["processes"]
    }
    current = {
        (process["pid"], process["startTicks"]): next(
            metric["value"]
            for metric in process["measurements"]
            if metric["name"] == "cpu_seconds"
        )
        for process in after["processes"]
    }
    common = previous.keys() & current.keys()
    elapsed = after_at - before_at
    cpu_delta = sum(max(0.0, current[identity] - previous[identity]) for identity in common)
    after["sampleIntervalSeconds"] = elapsed
    after["cpuSecondsDelta"] = cpu_delta
    after["cpuPercentOneCore"] = cpu_delta / elapsed * 100
    return after


def measure_latency(action: Callable[[], Any], repetitions: int = 3) -> dict[str, Any]:
    """Time an instrumented in-process operation; caller owns the operation and fixture."""
    if isinstance(repetitions, bool) or repetitions < 1 or repetitions > 100:
        raise ValueError("repetitions must be from 1 through 100")
    samples: list[float] = []
    for _ in range(repetitions):
        started = time.perf_counter()
        action()
        samples.append(time.perf_counter() - started)
    ordered = sorted(samples)
    p95_index = max(0, math.ceil(len(ordered) * 0.95) - 1)
    return {
        "samples": [{"name": "latency", "value": value, "unit": "s"} for value in samples],
        "minSeconds": min(samples),
        "medianSeconds": statistics.median(samples),
        "p95Seconds": ordered[p95_index],
        "maxSeconds": max(samples),
    }


def _terminate_group(process: subprocess.Popen[bytes], timeout: float = 2.0) -> bool:
    pgid = process.pid
    try:
        os.killpg(pgid, signal.SIGTERM)
    except ProcessLookupError:
        return process.poll() is not None

    if process.poll() is None:
        try:
            process.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            pass

    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            os.killpg(pgid, 0)
        except ProcessLookupError:
            return True
        time.sleep(0.05)
    try:
        os.killpg(pgid, signal.SIGKILL)
    except ProcessLookupError:
        return process.poll() is not None
    try:
        process.wait(timeout=timeout)
    except subprocess.TimeoutExpired:
        return False
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            os.killpg(pgid, 0)
        except ProcessLookupError:
            return True
        time.sleep(0.05)
    return False


def collect_controlled_command(
    command: list[str],
    *,
    duration_seconds: float,
    sample_interval: float,
    cwd: Path,
    environment: dict[str, str] | None = None,
    readiness_probe: Callable[[int], bool | None] | None = None,
    prepare_observation: Callable[[], None] | None = None,
    readiness_timeout: float = 30.0,
) -> dict[str, Any]:
    """Launch only the supplied argv in a new process group, sample it, then reap its tree."""
    if not command or not command[0]:
        raise ValueError("command must include an executable")
    if not math.isfinite(duration_seconds) or not 0 < duration_seconds <= 300:
        raise ValueError("duration must be greater than 0 and at most 300 seconds")
    if not math.isfinite(sample_interval) or not 0.05 <= sample_interval <= 60:
        raise ValueError("sample interval must be from 0.05 through 60 seconds")

    env = os.environ.copy()
    if environment:
        env.update(environment)
    started = time.monotonic()
    process = subprocess.Popen(
        command,
        cwd=cwd,
        env=env,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        start_new_session=True,
        shell=False,
    )
    samples: list[dict[str, Any]] = []
    startup_ui = None
    readiness_unavailable = "no window readiness adapter is connected"
    try:
        if readiness_probe is not None:
            readiness_deadline = time.monotonic() + readiness_timeout
            while time.monotonic() < readiness_deadline and process.poll() is None:
                ready = readiness_probe(process.pid)
                if ready is True:
                    startup_ui = time.monotonic() - started
                    readiness_unavailable = ""
                    break
                if ready is None:
                    readiness_unavailable = "wmctrl is unavailable; UI startup could not be measured"
                    break
                time.sleep(0.1)
            if startup_ui is None and readiness_unavailable == "no window readiness adapter is connected":
                readiness_unavailable = "window readiness signal not observed before timeout"
        if prepare_observation is not None and process.poll() is None:
            prepare_observation()
        observation_started = time.monotonic()
        deadline = observation_started + duration_seconds
        previous_cpu: dict[tuple[int, int], float] = {}
        previous_at: float | None = None
        while time.monotonic() < deadline and process.poll() is None:
            try:
                snapshot = collect_process_tree(process.pid)
            except MeasurementUnavailable:
                break
            now = time.monotonic()
            current_cpu = {
                (entry["pid"], entry["startTicks"]): next(
                    item["value"]
                    for item in entry["measurements"]
                    if item["name"] == "cpu_seconds"
                )
                for entry in snapshot["processes"]
            }
            if previous_at is not None:
                elapsed = now - previous_at
                common = previous_cpu.keys() & current_cpu.keys()
                delta = sum(
                    max(0.0, current_cpu[key] - previous_cpu[key]) for key in common
                )
                snapshot["cpuSecondsDelta"] = delta
                snapshot["cpuPercentOneCore"] = delta / elapsed * 100
            previous_cpu = current_cpu
            previous_at = now
            samples.append({"offsetSeconds": now - observation_started, **snapshot})
            time.sleep(min(sample_interval, max(0.0, deadline - time.monotonic())))
        exit_status = process.poll()
    finally:
        cleanup_ok = _terminate_group(process)

    return {
        "rootPid": process.pid,
        "startupUiSeconds": startup_ui,
        "uiReadyUnavailable": readiness_unavailable or None,
        "exitStatus": exit_status,
        "samples": samples,
        "cleanupSucceeded": cleanup_ok,
    }


def _window_ready_for_process_tree(root_pid: int) -> bool | None:
    wmctrl = shutil.which("wmctrl")
    if wmctrl is None:
        return None
    try:
        tree = collect_process_tree(root_pid)
        pids = {entry["pid"] for entry in tree["processes"]}
        result = subprocess.run(
            [wmctrl, "-lp"],
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
            timeout=1,
            check=False,
        )
    except (MeasurementUnavailable, OSError, subprocess.TimeoutExpired):
        return False
    if result.returncode != 0:
        return False
    for line in result.stdout.splitlines():
        fields = line.split(maxsplit=3)
        if len(fields) >= 3 and fields[2].isdecimal() and int(fields[2]) in pids:
            return True
    return False


def _private_profile(root: Path) -> dict[str, str]:
    environment = {}
    for name in ("XDG_CONFIG_HOME", "XDG_CACHE_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"):
        directory = root / name.removeprefix("XDG_").lower()
        directory.mkdir(parents=True, exist_ok=True, mode=0o700)
        os.chmod(directory, 0o700)
        environment[name] = str(directory)
    return environment


def _matching_user_process(executable: Path) -> bool:
    """Avoid launching or attaching to an existing same-user instance of the target app."""
    names = {executable.name.casefold(), executable.stem.casefold()}
    excluded = {os.getpid()}
    cursor = os.getpid()
    while cursor > 1:
        try:
            cursor = _read_process(cursor)["ppid"]
        except MeasurementUnavailable:
            break
        if cursor > 1:
            excluded.add(cursor)
    for entry in Path("/proc").iterdir():
        if not entry.name.isdecimal():
            continue
        try:
            pid = int(entry.name)
            if pid in excluded:
                continue
            identity = _read_process(pid)
            if identity["uid"] != os.getuid():
                continue
            comm = Path(f"/proc/{pid}/comm").read_text(encoding="utf-8").strip().casefold()
        except (MeasurementUnavailable, OSError):
            continue
        if comm in names:
            return True
    return False


def collect_repeated_runs(
    command: list[str],
    *,
    role: str,
    scenario: str,
    cache_state: str,
    repetitions: int,
    duration_seconds: float,
    sample_interval: float,
    cwd: Path,
    interactive: bool,
    fixture_path: Path | None = None,
) -> list[dict[str, Any]]:
    """Run fresh process groups with isolated XDG state; warm runs reuse only their temp profile."""
    if role not in {"arp", "baseline"}:
        raise ValueError("role must be arp or baseline")
    if cache_state not in {"cold", "warm"}:
        raise ValueError("cache state must be cold or warm")
    if isinstance(repetitions, bool) or repetitions < 1 or repetitions > 20:
        raise ValueError("repetitions must be from 1 through 20")
    if not cwd.is_dir():
        raise ValueError("working directory does not exist")

    records: list[dict[str, Any]] = []
    with tempfile.TemporaryDirectory(prefix="arp-measure-") as profile_name:
        profile_root = Path(profile_name)
        warm_profile = profile_root / role / scenario / "warm"
        for index in range(repetitions):
            run_id = str(uuid4())
            if interactive and sys.stdin.isatty():
                def prepare() -> None:
                    actions = {
                        "project-cold": "open the selected demo fixture from a cold isolated XDG profile",
                        "project-warm": "open the same demo fixture after warm profile reuse",
                        "editing": "edit a fixture file and use the language features under test",
                        "search": "run a search in the demo fixture",
                        "two-windows": "open the demo fixture in two application windows",
                        "closing": "close the application during the observation interval",
                    }
                    action = actions.get(scenario, "perform the requested scenario")
                    fixture = f" Fixture: {fixture_path.as_posix()}." if fixture_path else ""
                    input(
                        f"[{role} {scenario} {cache_state} {index + 1}/{repetitions}] "
                        f"{action}.{fixture} Press Enter to start the {duration_seconds:g}s "
                        "observation: "
                    )

                prepare_callback: Callable[[], None] | None = prepare
            elif scenario in INTERACTIVE_SCENARIOS:
                records.append(
                    {
                        "runId": run_id,
                        "role": role,
                        "scenario": scenario,
                        "cacheState": cache_state,
                        "repetition": index + 1,
                        "status": "not_run",
                        "reason": "interactive workflow requires a TTY and --interactive",
                        "measurements": None,
                    }
                )
                continue
            else:
                prepare_callback = None

            run_profile = (
                warm_profile if cache_state == "warm" else profile_root / role / scenario / run_id
            )
            profile_env = _private_profile(run_profile)
            observed = collect_controlled_command(
                command,
                duration_seconds=duration_seconds,
                sample_interval=sample_interval,
                cwd=cwd,
                environment=profile_env,
                readiness_probe=_window_ready_for_process_tree,
                prepare_observation=prepare_callback,
            )
            status = "passed" if observed["cleanupSucceeded"] and observed["samples"] else "failed"
            records.append(
                {
                    "runId": run_id,
                    "role": role,
                    "scenario": scenario,
                    "cacheState": cache_state,
                    "repetition": index + 1,
                    "status": status,
                    "startupUiSeconds": observed["startupUiSeconds"],
                    "uiReadyUnavailable": observed["uiReadyUnavailable"],
                    "rootPid": observed["rootPid"],
                    "samples": observed["samples"],
                    "cleanupSucceeded": observed["cleanupSucceeded"],
                    "exitStatus": observed["exitStatus"],
                }
            )
    return records


def write_json(path: Path, value: dict[str, Any]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    encoded = json.dumps(value, ensure_ascii=False, indent=2) + "\n"
    descriptor, temporary_name = tempfile.mkstemp(prefix=f".{path.name}.", dir=path.parent)
    try:
        with os.fdopen(descriptor, "w", encoding="utf-8") as stream:
            stream.write(encoded)
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(temporary_name, path)
    except Exception:
        try:
            os.unlink(temporary_name)
        except OSError:
            pass
        raise


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pid", type=int, help="snapshot a running same-user process tree")
    parser.add_argument("--output", type=Path, required=True, help="JSON output path")
    parser.add_argument("--duration-seconds", type=float, default=5.0)
    parser.add_argument("--sample-interval", type=float, default=1.0)
    parser.add_argument("--cwd", type=Path, default=ROOT)
    parser.add_argument(
        "--command",
        nargs=argparse.REMAINDER,
        help="controlled argv to launch; use `-- -- executable arg...`, never a shell string",
    )
    parser.add_argument("--app", type=Path, help="ArP executable for comparative runs")
    parser.add_argument("--baseline", type=Path, help="baseline executable for comparative runs")
    parser.add_argument("--matrix", type=Path, help="frozen fixture manifest")
    parser.add_argument("--target-id", help="matrix target whose fixture will be used")
    parser.add_argument("--scenario", action="append", choices=SCENARIOS)
    parser.add_argument("--app-arg", action="append", default=[])
    parser.add_argument("--baseline-arg", action="append", default=[])
    parser.add_argument("--repetitions", type=int, default=3)
    parser.add_argument(
        "--interactive",
        action="store_true",
        help="pause for manual editing/search/two-window scenarios in an isolated profile",
    )
    args = parser.parse_args()
    try:
        comparative = args.app is not None or args.baseline is not None or args.matrix is not None
        if comparative:
            if args.pid is not None or args.command:
                raise ValueError("comparative mode cannot be combined with --pid or --command")
            if args.app is None or args.baseline is None or args.matrix is None:
                raise ValueError("comparative mode requires --app, --baseline, and --matrix")
            if not args.app.is_file() or not os.access(args.app, os.X_OK):
                raise ValueError("ArP executable is absent or not executable")
            if not args.baseline.is_file() or not os.access(args.baseline, os.X_OK):
                raise ValueError("baseline executable is absent or not executable")
            matrix = json.loads(args.matrix.read_text(encoding="utf-8"))
            if not isinstance(matrix, dict) or not isinstance(matrix.get("targets"), list):
                raise ValueError("matrix has no target list")
            targets = matrix["targets"]
            target = next(
                (item for item in targets if item.get("id") == args.target_id),
                None,
            ) if args.target_id else (targets[0] if targets else None)
            if not isinstance(target, dict) or not isinstance(target.get("directory"), str):
                raise ValueError("requested target is missing or has no fixture directory")
            fixture = ROOT / "fixtures" / target["directory"]
            if not fixture.resolve().is_relative_to((ROOT / "fixtures").resolve()) or not fixture.is_dir():
                raise ValueError("fixture directory must exist inside fixtures/")
            scenarios = args.scenario or list(SCENARIOS)
            if not 1 <= args.repetitions <= 10:
                raise ValueError("comparative runs allow from 1 through 10 repetitions")
            if len(scenarios) * args.repetitions * 2 > 100:
                raise ValueError("comparative plan exceeds 100 controlled application runs")
            if not 0 < args.duration_seconds <= 300:
                raise ValueError("comparative duration must be at most 300 seconds")
            if not 0.05 <= args.sample_interval <= 60:
                raise ValueError("sample interval must be from 0.05 through 60 seconds")
            runs: list[dict[str, Any]] = []
            for scenario in scenarios:
                cache_state = (
                    "cold"
                    if scenario.endswith("-cold") or scenario == "project-cold"
                    else "warm"
                )
                for role, executable, extra_args in (
                    ("arp", args.app, args.app_arg),
                    ("baseline", args.baseline, args.baseline_arg),
                ):
                    if _matching_user_process(executable):
                        runs.extend(
                            {
                                "role": role,
                                "scenario": scenario,
                                "cacheState": cache_state,
                                "repetition": repetition,
                                "status": "not_run",
                                "reason": "matching application process already exists; no process launched",
                                "measurements": None,
                            }
                            for repetition in range(1, args.repetitions + 1)
                        )
                    else:
                        runs.extend(collect_repeated_runs(
                            [str(executable), *extra_args],
                            role=role,
                            scenario=scenario,
                            cache_state=cache_state,
                            repetitions=args.repetitions,
                            duration_seconds=args.duration_seconds,
                            sample_interval=args.sample_interval,
                            cwd=ROOT,
                            interactive=args.interactive,
                            fixture_path=fixture,
                        ))
            report = {
                "schemaVersion": 1,
                "generatedAt": datetime.now(timezone.utc).isoformat(timespec="seconds"),
                "matrix": args.matrix.name,
                "targetId": target["id"],
                "fixture": target["directory"],
                "matrixSha256": __import__("hashlib").sha256(
                    args.matrix.read_bytes()
                ).hexdigest(),
                "measurementMethod": {
                    "memory": "same-user process tree; PSS and RSS recorded separately in bytes",
                    "cpu": "process-tree CPU-time delta and percent of one logical core",
                    "startup": "wmctrl window owned by process tree; absent signal remains null",
                    "latency": "not_run until an editor operation adapter supplies a callback",
                },
                "runs": runs,
            }
            write_json(args.output, report)
            if any(run["status"] == "failed" for run in runs):
                return 1
            if any(run["status"] == "not_run" for run in runs):
                return 2
            return 0

        if args.pid is not None and args.command:
            raise ValueError("choose --pid or --command, not both")
        if args.pid is not None:
            value = sample_process_tree(args.pid, args.sample_interval)
        elif args.command:
            command = args.command[1:] if args.command[0] == "--" else args.command
            value = collect_controlled_command(
                command,
                duration_seconds=args.duration_seconds,
                sample_interval=args.sample_interval,
                cwd=args.cwd,
            )
        else:
            raise ValueError("provide --pid or --command")
        write_json(args.output, value)
    except (OSError, ValueError, MeasurementUnavailable) as error:
        print(f"Medição não disponível: {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
