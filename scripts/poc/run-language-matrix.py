#!/usr/bin/env python3
"""Run the real Phpactor stdio LSP against the checked-in US2 fixtures."""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import signal
import pathlib
import queue
import shutil
import subprocess
import threading
import time
import tempfile
import urllib.parse
import uuid


class LspProcess:
    def __init__(self, php: str, phar: pathlib.Path, root: pathlib.Path, php_target: str,
                 state_root: pathlib.Path):
        self.root = root.resolve()
        state_root.mkdir(parents=True, exist_ok=True)
        self.stderr_path = state_root / "phpactor.stderr.log"
        self.stderr_file = self.stderr_path.open("wb")
        child_env = dict(os.environ)
        child_env["XDG_CONFIG_HOME"] = str(state_root / "config")
        child_env["XDG_CACHE_HOME"] = str(state_root / "cache")
        child_env["XDG_DATA_HOME"] = str(state_root / "data")
        self.process = subprocess.Popen(
            [php, str(phar), "language-server", "--working-dir", str(self.root), "--quiet"],
            cwd=self.root,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=self.stderr_file,
            env=child_env,
            start_new_session=True,
        )
        self.events: queue.Queue[dict] = queue.Queue()
        self.notifications: list[dict] = []
        self.responses: dict[int, dict] = {}
        self.next_id = 1
        self.writer_lock = threading.Lock()
        self.reader = threading.Thread(target=self._read, daemon=True)
        self.reader.start()
        try:
            initialized = self.request(
            "initialize",
            {
                "processId": None,
                "rootUri": self.root.as_uri(),
                "workspaceFolders": [{"uri": self.root.as_uri(), "name": self.root.name}],
                "capabilities": {
                    "general": {"positionEncodings": ["utf-16"]},
                    "workspace": {"configuration": True, "workspaceFolders": True},
                    "textDocument": {
                        "completion": {"completionItem": {"snippetSupport": True}},
                        "definition": {},
                        "references": {},
                        "publishDiagnostics": {"relatedInformation": True},
                    },
                },
                "initializationOptions": {"php.version": php_target},
            },
            )
            self.encoding = initialized.get("capabilities", {}).get("positionEncoding", "utf-16")
            self.notify("initialized", {})
        except Exception:
            self._terminate_group()
            self.stderr_file.close()
            raise

    def _terminate_group(self) -> None:
        try:
            os.killpg(self.process.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            if self.process.poll() is None:
                self.process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            os.killpg(self.process.pid, signal.SIGKILL)
            self.process.wait(timeout=5)
        self.stderr_file.flush()
        self.stderr_file.close()

    def _write(self, message: dict) -> None:
        payload = json.dumps(message, separators=(",", ":")).encode()
        frame = f"Content-Length: {len(payload)}\r\n\r\n".encode() + payload
        with self.writer_lock:
            assert self.process.stdin is not None
            self.process.stdin.write(frame)
            self.process.stdin.flush()

    def _read(self) -> None:
        assert self.process.stdout is not None
        stream = self.process.stdout
        while True:
            headers: dict[str, str] = {}
            while True:
                line = stream.readline()
                if not line:
                    return
                if line in (b"\r\n", b"\n"):
                    break
                key, _, value = line.decode("ascii", "replace").partition(":")
                headers[key.lower()] = value.strip()
            length = int(headers.get("content-length", "0"))
            message = json.loads(stream.read(length))
            self.events.put(message)

    def _handle_server_request(self, message: dict) -> None:
        method = message["method"]
        response = {"jsonrpc": "2.0", "id": message["id"]}
        if method == "workspace/configuration":
            items = message.get("params", {}).get("items", [])
            response["result"] = [{"php.version": self._php_target} for _ in items]
        elif method == "workspace/workspaceFolders":
            response["result"] = [{"uri": self.root.as_uri(), "name": self.root.name}]
        elif method in {"window/showMessageRequest", "client/registerCapability",
                        "client/unregisterCapability", "window/workDoneProgress/create"}:
            response["result"] = None
        else:
            response["error"] = {"code": -32601, "message": "Method not supported"}
        self._write(response)

    def _wait_for(self, wanted_id: int, timeout: float = 60) -> dict:
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            if wanted_id in self.responses:
                return self.responses.pop(wanted_id)
            try:
                message = self.events.get(timeout=min(0.25, deadline - time.monotonic()))
            except queue.Empty:
                if self.process.poll() is not None:
                    raise RuntimeError(f"Phpactor exited with code {self.process.returncode}")
                continue
            if "method" in message and "id" in message:
                self._handle_server_request(message)
            elif "id" in message:
                self.responses[message["id"]] = message
            else:
                self.notifications.append(message)
        raise TimeoutError(f"Timed out waiting for LSP response {wanted_id}")

    def request(self, method: str, params: dict, timeout: float = 60) -> object:
        request_id = self.next_id
        self.next_id += 1
        if method == "initialize":
            self._php_target = params["initializationOptions"]["php.version"]
        self._write({"jsonrpc": "2.0", "id": request_id, "method": method, "params": params})
        response = self._wait_for(request_id, timeout)
        if "error" in response:
            raise RuntimeError(response["error"].get("message", "LSP request failed"))
        return response.get("result")

    def notify(self, method: str, params: dict) -> None:
        self._write({"jsonrpc": "2.0", "method": method, "params": params})

    def open_php_sources(self) -> None:
        for path in self.root.rglob("*.php"):
            if "vendor" in path.parts:
                continue
            text = path.read_text(encoding="utf-8")
            self.notify("textDocument/didOpen", {"textDocument": {
                "uri": path.resolve().as_uri(), "languageId": "php", "version": 1, "text": text
            }})

    def wait_diagnostics(self, uri: str, timeout: float = 12) -> list[dict]:
        deadline = time.monotonic() + timeout
        latest: list[dict] | None = None
        for event in self.notifications:
            if event.get("method") == "textDocument/publishDiagnostics":
                params = event.get("params", {})
                if params.get("uri") == uri:
                    latest = params.get("diagnostics", [])
        self.notifications.clear()
        if latest:
            return latest
        while time.monotonic() < deadline:
            try:
                event = self.events.get(timeout=0.25)
            except queue.Empty:
                continue
            if event.get("method") == "textDocument/publishDiagnostics":
                params = event.get("params", {})
                if params.get("uri") == uri:
                    latest = params.get("diagnostics", [])
                    if latest:
                        return latest
            elif "method" in event and "id" in event:
                self._handle_server_request(event)
            elif "id" in event:
                self.responses[event["id"]] = event
            else:
                self.notifications.append(event)
        return latest or []

    def close(self) -> None:
        try:
            self.request("shutdown", {}, timeout=8)
            self.notify("exit", {})
            self.process.wait(timeout=8)
        except Exception:
            self._terminate_group()
        else:
            self._terminate_group()


def location_path(location: dict) -> str:
    uri = location.get("uri", location.get("targetUri", ""))
    return pathlib.Path(urllib.parse.unquote(urllib.parse.urlparse(uri).path)).as_posix()


def workspace_path(location: dict, root: pathlib.Path) -> str:
    path = pathlib.Path(location_path(location))
    try:
        return path.relative_to(root).as_posix()
    except ValueError:
        return path.as_posix()


def completion_labels(lsp: LspProcess, uri: str, position: dict, expected: str,
                     timeout: float) -> dict:
    started = time.monotonic()
    deadline = started + timeout
    first_labels: list[str] | None = None
    labels: list[str] = []
    attempts = 0
    while True:
        value = lsp.request("textDocument/completion", {
            "textDocument": {"uri": uri}, "position": position,
            "context": {"triggerKind": 1},
        })
        items = value.get("items", []) if isinstance(value, dict) else (value or [])
        labels = [item.get("label", "") for item in items]
        attempts += 1
        if first_labels is None:
            first_labels = labels
        if any(expected.lower() in label.lower() for label in labels):
            break
        remaining = deadline - time.monotonic()
        if attempts >= 2 and remaining <= 0:
            break
        time.sleep(min(0.5, max(0, remaining)))
    return {
        "firstLabels": first_labels or [],
        "labels": labels,
        "attempts": attempts,
        "elapsedMs": round((time.monotonic() - started) * 1000),
    }


def run_target(target: dict, profile: dict, stage: pathlib.Path, php: str, phar: pathlib.Path,
               warmup_seconds: float, state_root: pathlib.Path,
               diagnostics_timeout: float, completion_timeout: float) -> list[dict]:
    root = (stage / target["directory"]).resolve()
    lsp: LspProcess | None = None
    results: list[dict] = []

    def record(case_id: str, expected: str, actual: object, passed: bool) -> None:
        results.append({"target": target["id"], "case": case_id, "expected": expected,
                        "actual": actual, "classification": "required" if case_id in
                        {"completion", "definition", "references", "diagnostics"} else "exploratory",
                        "status": "passed" if passed else "failed"})

    def text_uri(relative: str) -> str:
        return (root / relative).resolve().as_uri()

    try:
        lsp = LspProcess(php, phar, root, target["phpTarget"], state_root / target["id"])
        stale_invalid = root / profile["php-basic"]["diagnostics"]["file"]
        if stale_invalid.exists():
            stale_invalid.unlink()
        lsp.open_php_sources()
        time.sleep(warmup_seconds)
        basic = profile["php-basic"]
        definition = basic["definition"]
        definition_value = lsp.request("textDocument/definition", {
            "textDocument": {"uri": text_uri(definition["file"])}, "position": definition["position"]
        })
        completion_params = basic["completionClass"]
        class_result = completion_labels(
            lsp, text_uri(completion_params["file"]), completion_params["position"],
            "Greeting", min(3, completion_timeout),
        )
        method_params = basic["completionMethod"]
        method_result = completion_labels(
            lsp, text_uri(method_params["file"]), method_params["position"],
            "message", completion_timeout,
        )
        actual = {
            "classLabels": class_result["labels"],
            "methodLabels": method_result["labels"],
            "methodFirstResponse": method_result["firstLabels"],
            "methodAttempts": method_result["attempts"],
            "methodElapsedMs": method_result["elapsedMs"],
        }
        passed = any("Greeting" in label for label in class_result["labels"]) and any(
            "message" in label for label in method_result["labels"]
        )
        record("completion", "Sugestões incluem Greeting e Greeting::message.", actual, passed)

        value = definition_value
        locations = value if isinstance(value, list) else ([value] if value else [])
        actual_paths = [workspace_path(location, root) for location in locations]
        expected_path = definition["targetFile"]
        passed = expected_path in actual_paths
        record("definition", f"Destino em {definition['targetFile']}.", actual_paths, passed)

        refs = basic["references"]
        value = lsp.request("textDocument/references", {
            "textDocument": {"uri": text_uri(refs["file"])}, "position": refs["position"],
            "context": {"includeDeclaration": False}
        })
        actual_refs = sorted((workspace_path(item, root), item["range"]["start"]["line"])
                             for item in (value or []))
        expected_ref_paths = sorted((item["file"], item["line"]) for item in refs["expectedLocations"])
        record("references", "As duas chamadas esperadas, sem declaração.", actual_refs,
               actual_refs == expected_ref_paths)

        invalid = root / basic["diagnostics"]["file"]
        invalid.parent.mkdir(parents=True, exist_ok=True)
        invalid.write_text((stage / basic["diagnostics"]["template"]).read_text(encoding="utf-8"), encoding="utf-8")
        invalid_uri = invalid.resolve().as_uri()
        lsp.notify("textDocument/didOpen", {"textDocument": {
            "uri": invalid_uri, "languageId": "php", "version": 1,
            "text": invalid.read_text(encoding="utf-8")
        }})
        diagnostics = lsp.wait_diagnostics(invalid_uri, diagnostics_timeout)
        record("diagnostics", "Erro de sintaxe publicado em examples/invalid.php.",
               [{"severity": item.get("severity"), "message": item.get("message")} for item in diagnostics],
               bool(diagnostics))

        if target.get("laravelMajor") is not None:
            dynamic_cases = [
                ("eloquent-completion", "eloquentCompletion", "published"),
                ("eloquent-definition", "eloquentDefinition", "src/Post.php"),
                ("facade-completion", "facadeCompletion", "get"),
                ("facade-definition", "facadeDefinition", "Repository.php"),
            ]
            laravel = profile["laravel"]
            for case_id, key, expected in dynamic_cases:
                spec = laravel[key]
                value = lsp.request(
                    "textDocument/completion" if "completion" in case_id else "textDocument/definition",
                    {"textDocument": {"uri": text_uri(spec["file"])}, "position": spec["position"],
                     **({"context": {"triggerKind": 1}} if "completion" in case_id else {})},
                )
                if "completion" in case_id:
                    found = [item.get("label", "") for item in (value.get("items", []) if isinstance(value, dict) else (value or []))]
                    passed = any(expected.lower() in label.lower() for label in found)
                    actual = found
                else:
                    locations = value if isinstance(value, list) else ([value] if value else [])
                    actual = [workspace_path(location, root) for location in locations]
                    passed = any(expected in path for path in actual)
                record(case_id, f"Resultado esperado inclui {expected}.", actual, passed)
    except Exception as error:
        completed = {item["case"] for item in results}
        cases = ["completion", "definition", "references", "diagnostics"]
        if target.get("laravelMajor") is not None:
            cases.extend(["eloquent-completion", "eloquent-definition", "facade-completion", "facade-definition"])
        for case_id in cases:
            if case_id not in completed:
                log_path = state_root / target["id"] / "phpactor.stderr.log"
                error_details = str(error)
                if log_path.exists():
                    error_details += " | stderr: " + log_path.read_text(errors="replace")[-2000:]
                results.append({"target": target["id"], "case": case_id,
                                "expected": "Executar consulta LSP contra a expectativa do manifesto",
                                "actual": f"not executed: {error_details}",
                                "classification": "required" if case_id in
                                {"completion", "definition", "references", "diagnostics"} else "exploratory",
                                "status": "not_run"})
    finally:
        if lsp is not None:
            lsp.close()
        shutil.rmtree(state_root / target["id"], ignore_errors=True)
    return results


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--fixtures", type=pathlib.Path, required=True,
                        help="staged fixtures directory; Laravel vendor trees must be installed")
    parser.add_argument("--php", default="php")
    parser.add_argument("--phpactor", type=pathlib.Path, required=True)
    parser.add_argument("--output", type=pathlib.Path, required=True)
    parser.add_argument("--target", help="run one manifest target id")
    parser.add_argument("--warmup-seconds", type=float, default=20.0,
                        help="bounded startup window for Phpactor workspace indexing")
    parser.add_argument("--diagnostics-timeout", type=float, default=8.0,
                        help="maximum seconds to wait for a diagnostics notification")
    parser.add_argument("--completion-timeout", type=float, default=2.0,
                        help="retry an empty completion briefly after the indexing window")
    args = parser.parse_args()
    manifest_path = args.fixtures / "manifest.json"
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    profiles = manifest["fixtureProfiles"]
    results: list[dict] = []
    state_root = pathlib.Path(tempfile.mkdtemp(prefix="arp-poc-us2-phpactor-state-"))
    targets = [target for target in manifest["targets"]
               if not args.target or target["id"] == args.target]
    if args.target and not targets:
        parser.error(f"target not found in manifest: {args.target}")
    for target in targets:
        results.extend(run_target(target, profiles, args.fixtures, args.php, args.phpactor,
                                  args.warmup_seconds, state_root, args.diagnostics_timeout,
                                  args.completion_timeout))
        passed = sum(item["status"] == "passed" for item in results if item["target"] == target["id"])
        print(f"{target['id']}: {passed} passed / {sum(item['target'] == target['id'] for item in results)} recorded", flush=True)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps({
        "executedAt": dt.datetime.now(dt.timezone.utc).isoformat(),
        "phpactor": "2026.11.22.0",
        "phpactorSha256": "1ae84e18348754a94ad28b14d3ec341aded0d2c082be61e155bc33fc42690659",
        "php": subprocess.run([args.php, "-v"], capture_output=True, text=True).stdout.splitlines()[0],
        "protocol": "stdio LSP; initialize php.version per manifest; UTF-16",
        "indexingWindowSeconds": args.warmup_seconds,
        "emptyCompletionRetrySeconds": args.completion_timeout,
        "fixtureSource": "checked-in fixtures copied to temporary workspaces; Laravel vendor installed offline",
        "stateIsolation": "XDG config/cache/data separated per target",
        "results": results,
    }, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    counts = {status: sum(item["status"] == status for item in results) for status in ("passed", "failed", "not_run")}
    print(json.dumps(counts, ensure_ascii=False))
    return 1 if counts["failed"] or counts["not_run"] else 0


if __name__ == "__main__":
    raise SystemExit(main())
