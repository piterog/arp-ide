"""Sonda sintética local de permissões. Não demonstra isolamento do JamirX."""

import os
from pathlib import Path
import signal
import stat
import subprocess
import sys
from tempfile import TemporaryDirectory


CHILD = """
import errno
import os
import sys

if os.getresuid() != (1, 1, 1) or os.getresgid() != (1, 1, 1):
    raise SystemExit(10)
with open("/proc/self/uid_map", encoding="ascii") as mapping:
    ranges = [tuple(map(int, line.split())) for line in mapping]
host_uid = int(sys.argv[1])
if (0, host_uid, 1) not in ranges or not any(
    start == 1 and outer != host_uid and size > 0 for start, outer, size in ranges
):
    raise SystemExit(10)
with open("/proc/self/gid_map", encoding="ascii") as mapping:
    ranges = [tuple(map(int, line.split())) for line in mapping]
host_gid = int(sys.argv[2])
if (0, host_gid, 1) not in ranges or not any(
    start == 1 and outer != host_gid and size > 0 for start, outer, size in ranges
):
    raise SystemExit(10)
if os.getgroups():
    raise SystemExit(10)
with open("/proc/self/status", encoding="ascii") as status:
    cap_lines = [line for line in status if line.startswith("CapEff:")]
if len(cap_lines) != 1 or int(cap_lines[0].split()[1], 16) != 0:
    raise SystemExit(10)

with open("allowed/control", "rb") as control:
    if control.read() != b"before":
        raise SystemExit(11)
with open("allowed/control", "r+b") as control:
    control.write(b"edited")
    control.seek(0)
    if control.read() != b"edited":
        raise SystemExit(12)

for flags, failure in ((os.O_RDONLY, 13), (os.O_WRONLY, 14)):
    try:
        fd = os.open("sentinel", flags | os.O_NOFOLLOW)
    except OSError as error:
        if error.errno != errno.EACCES:
            raise SystemExit(failure)
    else:
        os.close(fd)
        raise SystemExit(failure)
"""


def snapshot(path: Path, mode: int, content: bytes) -> tuple[int, int]:
    info = path.lstat()
    if (not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid()
            or stat.S_IMODE(info.st_mode) != mode or path.read_bytes() != content):
        raise ValueError("fixture")
    return info.st_dev, info.st_ino


def confirm_group_exit(group: int) -> None:
    try:
        os.killpg(group, 0)
    except ProcessLookupError:
        return
    except OSError as error:
        raise RuntimeError("não foi possível verificar o grupo da sonda") from error
    raise RuntimeError("grupo da sonda ainda existe; encerramento não confirmado")


def wait_for_probe(child: subprocess.Popen) -> int:
    try:
        status = child.wait(timeout=10)
    except BaseException:
        try:
            os.killpg(child.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        finally:
            try:
                child.wait(timeout=2)
            except subprocess.TimeoutExpired as error:
                raise RuntimeError("encerramento não confirmado") from error
            confirm_group_exit(child.pid)
        raise
    confirm_group_exit(child.pid)
    return status


def probe(root: Path) -> str:
    allowed = root / "allowed"
    allowed.mkdir()
    allowed.chmod(0o711)
    control = allowed / "control"
    sentinel = root / "sentinel"
    control.write_bytes(b"before")
    sentinel.write_bytes(b"private")
    control.chmod(0o666)
    sentinel.chmod(0o600)
    original = snapshot(control, 0o666, b"before")
    protected = snapshot(sentinel, 0o600, b"private")
    root.chmod(0o711)
    command = [
        "/usr/bin/unshare", "--user", "--map-root-user", "--map-auto",
        "--setgid", "1", "--setuid", "1", "/usr/bin/python3", "-I", "-S", "-c", CHILD,
        str(os.getuid()), str(os.getgid()),
    ]
    child = subprocess.Popen(
        command, cwd=root, env={"PATH": "/usr/bin:/usr/sbin", "LC_ALL": "C"},
        stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        close_fds=True, start_new_session=True,
    )
    status = wait_for_probe(child)
    if snapshot(sentinel, 0o600, b"private") != protected:
        return "sentinela substituída"
    if status:
        return {
            10: "identidade interna inválida",
            11: "controle de leitura falhou",
            12: "controle de escrita falhou",
            13: "leitura sem EACCES",
            14: "escrita sem EACCES",
        }.get(status, "falha no namespace, mapeamento ou execução")
    if snapshot(control, 0o666, b"edited") != original:
        return "controle substituído"
    return ""


def main() -> int:
    print("Permissões locais sintéticas. Não demonstram isolamento do JamirX.")
    if (len(sys.argv) != 1 or sys.platform != "linux"
            or os.getresuid() != (os.getuid(),) * 3 or not os.getuid()):
        print("Requer Linux, usuário comum e nenhum argumento.")
        return 1
    try:
        with TemporaryDirectory(dir="/tmp") as directory:
            error = probe(Path(directory))
    except subprocess.TimeoutExpired:
        error = "tempo limite excedido"
    except RuntimeError as failure:
        error = str(failure)
    except (OSError, ValueError):
        error = "falha na preparação, verificação, encerramento ou limpeza"
    if error:
        print("Falha:", error)
        return 1
    print("Controle lido e alterado. Aberturas de leitura e escrita da sentinela negadas com EACCES; conteúdo intacto.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
