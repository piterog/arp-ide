"""Prova funcional local do harness sintético, sem GUI ou alvos do host.

Esta sonda verifica uma única requisição fechada e um filho cooperante criado
por ela. Não demonstra isolamento, autenticação ou proteção same-UID de um
bootstrap real. A coleta só cobre o filho/grupo criado neste cenário.
"""

from __future__ import annotations

import errno
import fcntl
import io
import json
import os
import select
import selectors
import signal
import subprocess
import sys
import threading
import time
from typing import Any


REQUEST_KEYS = frozenset({"version", "operation"})
REQUEST_VERSION = 1
REQUEST_OPERATION = "synthetic_probe"
MAX_REQUEST_BYTES = 1024
REQUEST_TIMEOUT_SECONDS = 3.0
MAX_MESSAGE_BYTES = 4096
READY_TIMEOUT_SECONDS = 3.0
CHILD_TIMEOUT_SECONDS = 3.0
CLEANUP_TIMEOUT_SECONDS = 2.0
SENTINEL_FD_MIN = 200
CHILD_ENV = {"PATH": "/usr/bin:/bin", "LC_ALL": "C"}

CHILD_CODE = r'''
import json
import errno
import os
import sys

if len(sys.argv) != 2 or not sys.argv[1].isascii() or not sys.argv[1].isdigit():
    raise SystemExit(20)
sentinel_fd = int(sys.argv[1])
try:
    os.fstat(sentinel_fd)
except OSError as error:
    if error.errno != errno.EBADF:
        raise
    sentinel_open = False
else:
    sentinel_open = True

print(json.dumps({
    "kind": "ready",
    "effect": "synthetic_child_started",
    "argv": sys.argv,
    "env": dict(os.environ),
    "sentinel_fd": sentinel_fd,
    "sentinel_open": sentinel_open,
}, separators=(",", ":")), flush=True)

command = sys.stdin.readline(32)
if command != "cancel\n":
    raise SystemExit(21)
print('{"kind":"cancelled","effect":"synthetic_child_stopped"}', flush=True)
'''


class ProbeError(RuntimeError):
    """A probe failed or could not confirm its bounded observation."""


def validate_request(value: object) -> dict[str, object]:
    """Validate the closed input shape before creating any child or FD."""
    if not isinstance(value, dict) or frozenset(value) != REQUEST_KEYS:
        raise ProbeError("requisição inválida: campos esperados são version e operation")
    version = value["version"]
    operation = value["operation"]
    if type(version) is not int or version != REQUEST_VERSION:
        raise ProbeError("versão de requisição não suportada")
    if type(operation) is not str or operation != REQUEST_OPERATION:
        raise ProbeError("operação não permitida")
    return {"version": version, "operation": operation}


def _read_line(process: subprocess.Popen[str], timeout: float) -> str:
    if process.stdout is None:
        raise ProbeError("canal de saída do filho ausente")
    # TextIOWrapper.readline() can wait for a newline after select() reports
    # only a partial write. Read raw bytes under one deadline, without read-ahead.
    deadline = time.monotonic() + max(0.0, timeout)
    data = bytearray()
    selector = selectors.DefaultSelector()
    try:
        selector.register(process.stdout.fileno(), selectors.EVENT_READ)
        while True:
            if time.monotonic() >= deadline:
                raise ProbeError("tempo limite aguardando resposta do filho sintético")
            if not selector.select(timeout=max(0.0, deadline - time.monotonic())):
                raise ProbeError("tempo limite aguardando resposta do filho sintético")
            chunk = os.read(process.stdout.fileno(), 1)
            if not chunk:
                raise ProbeError("resposta incompleta do filho sintético")
            data.extend(chunk)
            if len(data) > MAX_MESSAGE_BYTES:
                raise ProbeError("resposta do filho acima do limite")
            if chunk == b"\n":
                try:
                    return data.decode("utf-8", errors="strict")
                except UnicodeError as error:
                    raise ProbeError("resposta UTF-8 inválida do filho sintético") from error
    finally:
        selector.close()


def _decode_message(line: str) -> dict[str, Any]:
    try:
        value = json.loads(line)
    except (json.JSONDecodeError, UnicodeError) as error:
        raise ProbeError("resposta JSON inválida do filho sintético") from error
    if not isinstance(value, dict):
        raise ProbeError("resposta do filho não é um objeto")
    return value


def _confirm_group_gone(group_id: int) -> None:
    deadline = time.monotonic() + CLEANUP_TIMEOUT_SECONDS
    while True:
        try:
            os.killpg(group_id, 0)
        except ProcessLookupError:
            return
        except OSError as error:
            raise ProbeError("não foi possível confirmar o grupo sintético") from error
        if time.monotonic() >= deadline:
            raise ProbeError("grupo sintético ainda presente após encerramento")
        time.sleep(0.02)


def _read_stderr(process: subprocess.Popen[str]) -> str:
    if process.stderr is None:
        return ""
    message = process.stderr.read(MAX_MESSAGE_BYTES + 1)
    if len(message) > MAX_MESSAGE_BYTES:
        raise ProbeError("diagnóstico do filho excedeu o limite")
    return message


def _stop_own_child(process: subprocess.Popen[str]) -> None:
    """Stop and check only the process group created by this probe."""
    # Once the leader was reaped, its numeric PID might be reused. Do not
    # signal a group by that stale number; confirm absence or report uncertainty.
    if process.poll() is None:
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        except OSError as error:
            raise ProbeError("falha ao encerrar o grupo próprio da sonda") from error
    try:
        process.wait(timeout=CLEANUP_TIMEOUT_SECONDS)
    except subprocess.TimeoutExpired as error:
        raise ProbeError("coleta do filho sintético não confirmada") from error
    _confirm_group_gone(process.pid)
    diagnostic = _read_stderr(process)
    if diagnostic:
        raise ProbeError(f"filho sintético reportou erro: {diagnostic.strip()}")


def run_probe(
    request: object,
    cancellation: threading.Event | None = None,
) -> dict[str, Any]:
    """Run the fixed operation once and return its observed synthetic report."""
    validated = validate_request(request)
    if cancellation is not None and cancellation.is_set():
        raise ProbeError("sonda cancelada antes da criação do filho")

    read_fd, write_fd = os.pipe()
    sentinel_fd = -1
    process: subprocess.Popen[str] | None = None
    try:
        sentinel_fd = fcntl.fcntl(write_fd, fcntl.F_DUPFD, SENTINEL_FD_MIN)
        os.set_inheritable(sentinel_fd, True)
        os.close(read_fd)
        read_fd = -1
        os.close(write_fd)
        write_fd = -1

        command = [sys.executable, "-I", "-c", CHILD_CODE, str(sentinel_fd)]
        try:
            process = subprocess.Popen(
                command,
                stdin=subprocess.PIPE,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
                encoding="utf-8",
                errors="strict",
                bufsize=1,
                env=CHILD_ENV.copy(),
                close_fds=True,
                start_new_session=True,
            )
        except OSError as error:
            raise ProbeError("não foi possível iniciar o filho sintético fixo") from error

        ready = _decode_message(_read_line(process, READY_TIMEOUT_SECONDS))
        expected_argv = ["-c", str(sentinel_fd)]
        if ready != {
            "kind": "ready",
            "effect": "synthetic_child_started",
            "argv": expected_argv,
            "env": CHILD_ENV,
            "sentinel_fd": sentinel_fd,
            "sentinel_open": False,
        }:
            raise ProbeError("controle positivo ou inspeção de argv/env/FD falhou")

        if cancellation is not None and cancellation.is_set():
            raise ProbeError("sonda cancelada durante a observação positiva")
        if process.stdin is None:
            raise ProbeError("canal de controle do filho ausente")
        process.stdin.write("cancel\n")
        process.stdin.flush()
        stopped = _decode_message(_read_line(process, CHILD_TIMEOUT_SECONDS))
        if stopped != {
            "kind": "cancelled",
            "effect": "synthetic_child_stopped",
        }:
            raise ProbeError("confirmação de cancelamento do filho inválida")
        try:
            status = process.wait(timeout=CHILD_TIMEOUT_SECONDS)
        except subprocess.TimeoutExpired as error:
            raise ProbeError("filho não terminou após cancelamento") from error
        if status != 0:
            raise ProbeError("filho terminou com erro após cancelamento")
        _confirm_group_gone(process.pid)
        diagnostic = _read_stderr(process)
        if diagnostic:
            raise ProbeError(f"filho sintético reportou erro: {diagnostic.strip()}")
        return {
            "request": validated,
            "positive_control": ready["effect"],
            "argv": ready["argv"],
            "env": ready["env"],
            "sentinel_fd": sentinel_fd,
            "sentinel_inherited": ready["sentinel_open"],
            "cancel_effect": stopped["effect"],
            "child_exit": status,
            "own_group_gone": True,
        }
    except BaseException as original_error:
        if process is not None:
            try:
                _stop_own_child(process)
            except BaseException as cleanup_error:
                raise ProbeError(
                    "falha original "
                    f"({type(original_error).__name__}: {original_error}); "
                    f"limpeza incerta: {cleanup_error}"
                ) from cleanup_error
        raise
    finally:
        if process is not None:
            for stream in (process.stdin, process.stdout, process.stderr):
                if stream is not None:
                    stream.close()
        for fd in (read_fd, write_fd, sentinel_fd):
            if fd >= 0:
                try:
                    os.close(fd)
                except OSError as error:
                    if error.errno != errno.EBADF:
                        raise ProbeError("falha ao fechar FD próprio da sonda") from error


def _read_request(stream: Any) -> object:
    try:
        fd = stream.buffer.fileno()
    except (AttributeError, io.UnsupportedOperation):
        # In-memory streams are used by unit tests and cannot wait on an FD.
        raw = stream.buffer.read(MAX_REQUEST_BYTES + 1)
    else:
        deadline = time.monotonic() + REQUEST_TIMEOUT_SECONDS
        data = bytearray()
        while True:
            if time.monotonic() >= deadline:
                raise ProbeError("tempo limite aguardando requisição")
            readable, _, _ = select.select([fd], [], [], max(0.0, deadline - time.monotonic()))
            if not readable:
                raise ProbeError("tempo limite aguardando requisição")
            chunk = os.read(fd, MAX_REQUEST_BYTES + 1 - len(data))
            if not chunk:
                break
            data.extend(chunk)
            if len(data) > MAX_REQUEST_BYTES:
                raise ProbeError("requisição acima do limite")
        raw = bytes(data)
    if len(raw) > MAX_REQUEST_BYTES:
        raise ProbeError("requisição acima do limite")
    try:
        return json.loads(raw.decode("utf-8"))
    except (UnicodeError, json.JSONDecodeError) as error:
        raise ProbeError("requisição JSON inválida") from error


def main(argv: list[str] | None = None) -> int:
    arguments = sys.argv[1:] if argv is None else argv
    if arguments:
        print("A sonda não aceita argumentos.", file=sys.stderr)
        return 2
    try:
        request = _read_request(sys.stdin)
        report = run_probe(request)
    except (OSError, ProbeError) as error:
        print(f"Falha: {error}", file=sys.stderr)
        return 1
    print(json.dumps(report, sort_keys=True))
    print("Sonda funcional sintética concluída; não demonstra isolamento real.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
