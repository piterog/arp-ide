#!/usr/bin/env python3
"""Inspect installed CLI help offline with isolated account configuration."""

import os
from pathlib import Path
import resource
import shutil
import socket
import subprocess
import sys
import tempfile


TOOLS = (
    ("codex version", "codex", ["--version"], ()),
    ("codex exec help", "codex", ["exec", "--help"],
     ("--sandbox", "--output-schema", "--ephemeral")),
    ("codex debug help", "codex", ["debug", "prompt-input", "--help"], ()),
    ("claude version", "claude", ["--version"], ()),
    ("claude help", "claude", ["--help"],
     ("--tools", "--strict-mcp-config", "--disable-slash-commands")),
)


def child(original_inode: int):
    if (os.stat("/proc/self/ns/net").st_ino == original_inode
            or {name for _, name in socket.if_nameindex()} != {"lo"}):
        raise SystemExit("Namespace de rede não está restrito ao loopback.")
    with tempfile.TemporaryDirectory(prefix="arp-ai-help-fixture-") as temporary:
        root = Path(temporary)
        env = {"PATH": "/usr/bin:/bin", "HOME": str(root), "LANG": "C.UTF-8",
               "XDG_CONFIG_HOME": str(root / "config"), "XDG_CACHE_HOME": str(root / "cache"),
               "XDG_DATA_HOME": str(root / "data"), "XDG_STATE_HOME": str(root / "state"),
               "CODEX_HOME": str(root / "codex")}
        failures = []
        for label, name, arguments, flags in TOOLS:
            executable = shutil.which(name) or str(Path.home() / ".local/bin" / name)
            path = Path(executable)
            if not path.is_file():
                print(f"{label}: executável ausente")
                failures.append(label)
                continue
            metadata = path.stat()
            if metadata.st_uid not in (os.geteuid(), 0) or metadata.st_mode & 0o022 or not metadata.st_mode & 0o111:
                print(f"{label}: permissões do executável não aceitas")
                failures.append(label)
                continue
            output, error = root / "stdout", root / "stderr"
            with output.open("wb") as stdout, error.open("wb") as stderr:
                result = subprocess.run(
                    [executable, *arguments], cwd=root, env=env, stdin=subprocess.DEVNULL,
                    stdout=stdout, stderr=stderr, timeout=15, check=False,
                )
            if result.returncode:
                print(f"{label}: falhou com código {result.returncode}")
                failures.append(label)
                continue
            data = output.read_bytes()
            if len(data) > 1024 * 1024 or error.stat().st_size > 1024 * 1024:
                raise RuntimeError(f"{label}: saída excedeu 1 MiB")
            text = data.decode("utf-8", errors="replace")
            if not flags:
                first = text.splitlines()[0] if text.splitlines() else "(saída vazia)"
                first = "".join(character for character in first if character.isprintable())[:120]
                print(f"{label}: {first}")
            else:
                print(f"{label}: " + ", ".join(
                    f"{flag}={'presente' if flag in text else 'ausente'}" for flag in flags
                ))
        if failures:
            raise SystemExit("Consultas com falha: " + ", ".join(failures))


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--inside":
        resource.setrlimit(resource.RLIMIT_FSIZE, (1024 * 1024, 1024 * 1024))
        child(int(sys.argv[2]))
    elif len(sys.argv) == 1:
        original_inode = os.stat("/proc/self/ns/net").st_ino
        os.execv("/usr/bin/unshare", ["/usr/bin/unshare", "--user", "--map-current-user",
                 "--net", "--fork", "--kill-child", sys.executable,
                 str(Path(__file__).resolve()), "--inside", str(original_inode)])
    else:
        raise SystemExit("Argumento inválido.")
