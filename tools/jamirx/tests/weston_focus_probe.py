"""Exercita apenas o modelo sintético da ADR 040."""

import os
from pathlib import Path
import signal
import shutil
import subprocess
import sys
from tempfile import mkdtemp
import time


def confirm_cleanup(group: int) -> None:
    # Only the original group is observable. Descendants that leave the
    # group or session are outside this check. Never signal a reaped group.
    deadline = time.monotonic() + 2
    while True:
        try:
            os.killpg(group, 0)
        except ProcessLookupError:
            return
        if time.monotonic() >= deadline:
            raise RuntimeError("Grupo ainda presente após o prazo de limpeza")
        time.sleep(0.02)


def run_step(command: list, directory: str, timeout: int) -> None:
    process = subprocess.Popen(
        command,
        cwd=directory,
        env={"PATH": "/usr/bin", "TMPDIR": directory},
        stdin=subprocess.DEVNULL,
        start_new_session=True,
    )
    try:
        status = process.wait(timeout=timeout)
    except (KeyboardInterrupt, OSError, subprocess.TimeoutExpired):
        try:
            if process.returncode is None:
                os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        finally:
            process.wait(timeout=2)
        confirm_cleanup(process.pid)
        raise
    confirm_cleanup(process.pid)
    if status:
        raise subprocess.CalledProcessError(status, command)


def main() -> int:
    if len(sys.argv) != 1:
        print("O roteiro sintético não aceita argumentos.", file=sys.stderr)
        return 1
    tests = Path(__file__).resolve().parent
    experiments = tests.parent / "experiments"
    directory = None
    try:
        directory = mkdtemp(prefix="jamirx-focus-", dir="/tmp")
        executable = Path(directory) / "focus-model"
        run_step(
            [
                "/usr/bin/cc", "-std=c11", "-Wall", "-Wextra", "-Werror",
                "-pedantic", "-UNDEBUG", "-I", experiments,
                experiments / "weston_guard.c", tests / "weston_focus_model.c",
                "-o", executable,
            ],
            directory, timeout=15,
        )
        run_step([executable], directory, timeout=5)
        shutil.rmtree(directory)
        directory = None
    except KeyboardInterrupt:
        print("Teste sintético interrompido.", file=sys.stderr)
        return 130
    except (OSError, RuntimeError, subprocess.SubprocessError) as error:
        print(f"Falha no teste sintético de foco: {error}", file=sys.stderr)
        return 1
    finally:
        if directory is not None:
            print(f"Limpeza não concluída. Verifique o diretório {directory}", file=sys.stderr)
    print("Modelo sintético aprovado. A geração de foco vem do chamador.")
    print("O teste não demonstra corridas reais nem garantias do Weston.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
