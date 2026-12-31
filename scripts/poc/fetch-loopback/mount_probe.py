#!/usr/bin/env python3
"""Exercise fixture-only transport under a private mounted config; not product code."""

import os
import fcntl
import stat
from pathlib import Path
import socket
import subprocess
import tempfile
from urllib.parse import urlsplit


def main():
    if os.environ.get("ARP_FETCH_LOOPBACK_APPROVED") != "1":
        raise SystemExit("A prova exige o roteiro de loopback autorizado.")
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        raise SystemExit("A prova exige namespace de rede com somente loopback.")
    url = os.environ["ARP_FETCH_LOOPBACK_URL"]
    parsed = urlsplit(url)
    if (parsed.scheme not in ("ssh", "https") or parsed.hostname != "127.0.0.1"
            or parsed.port is None or parsed.port <= 1024 or not parsed.path
            or parsed.password is not None or parsed.query or parsed.fragment
            or not url.isascii() or any(c.isspace() or c in '\\"' for c in url)):
        raise SystemExit("URL fora do escopo da fixture.")
    expected = os.environ["ARP_FETCH_LOOPBACK_EXPECT"]
    oid = os.environ["ARP_FETCH_LOOPBACK_EXPECT_OID"]
    if expected not in ("ok", "unknown-host", "auth-denied"):
        raise SystemExit("Resultado de fixture inválido.")
    if len(oid) not in (40, 64) or any(c not in "0123456789abcdef" for c in oid):
        raise SystemExit("Identificador de fixture inválido.")

    env = dict(os.environ, GIT_ALLOW_PROTOCOL="ssh:https", GIT_TERMINAL_PROMPT="0",
               GIT_AUTHOR_NAME="ArP fixture", GIT_AUTHOR_EMAIL="fixture@example.invalid",
               GIT_COMMITTER_NAME="ArP fixture", GIT_COMMITTER_EMAIL="fixture@example.invalid")
    # The harness supplies only a synthetic loopback URL. Do not forward it to Git
    # or its children in the environment; their config is the source of the URL.
    env.pop("ARP_FETCH_LOOPBACK_URL", None)
    restricted = ["/usr/bin/setpriv", "--bounding-set=-all", "--inh-caps=-all",
                  "--ambient-caps=-all", "--no-new-privs"]

    def run(command, *, check=True, pass_fds=()):
        return subprocess.run(command, env=env, check=check, pass_fds=pass_fds,
                              capture_output=True, timeout=30)

    reflink = os.environ.get("ARP_FETCH_REFLINK_PROBE") == "1"
    pinned = os.environ.get("ARP_FETCH_PINNED_PROBE") == "1"
    if reflink and not pinned:
        raise SystemExit("A prova reflink exige diretório Git fixado.")
    fixture_parent = Path(__file__).resolve().parents[3] if reflink else None
    with tempfile.TemporaryDirectory(prefix="arp-mounted-fetch-fixture-", dir=fixture_parent) as temporary:
        root = Path(temporary)
        repo, mountpoint = root / "repo", root / "private"
        mountpoint.mkdir()
        run(["/usr/bin/git", "init", "--initial-branch=main", "--template=", str(repo)])
        (repo / "fixture.txt").write_text("local fixture\n", encoding="utf-8")
        run(["/usr/bin/git", "-C", str(repo), "add", "fixture.txt"])
        run(["/usr/bin/git", "-C", str(repo), "commit", "-m", "fixture"])
        with (repo / ".git/config").open("a", encoding="utf-8") as config:
            config.write(f'\n[remote "fixture"]\n url = "{url}"\n')
        head = run(["/usr/bin/git", "-C", str(repo), "rev-parse", "HEAD"]).stdout
        index = (repo / ".git/index").read_bytes()
        file = (repo / "fixture.txt").read_bytes()
        original_fd = os.open(repo / ".git/config", os.O_WRONLY | os.O_APPEND)
        git_fd = os.open(repo / ".git", os.O_RDONLY | os.O_DIRECTORY)
        config_target = repo / ".git/config"
        index_path = repo / ".git/index"
        clone_fd = None
        tmpfs_mounted = False
        config_mounted = False
        try:
            if reflink:
                source_fd = os.open(repo / ".git/config", os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC)
                try:
                    if not stat.S_ISREG(os.fstat(source_fd).st_mode):
                        raise RuntimeError("Configuração de fixture não é arquivo regular.")
                    clone_fd = os.open(repo, os.O_TMPFILE | os.O_RDWR | os.O_CLOEXEC, 0o600)
                    fcntl.ioctl(clone_fd, 0x40049409, source_fd)  # Linux FICLONE
                finally:
                    os.close(source_fd)
                if os.fstat(clone_fd).st_size > 65536 or os.fstat(clone_fd).st_nlink != 0:
                    raise RuntimeError("Cópia de configuração de fixture excedeu os limites.")
                selected = run(["/usr/bin/git", "config", "--file", f"/proc/self/fd/{clone_fd}",
                                "--no-includes", "--get-all", "remote.fixture.url"],
                               pass_fds=(clone_fd,)).stdout.splitlines()
                if selected != [url.encode()]:
                    raise RuntimeError("URL capturada diverge da fixture.")
                url = selected[0].decode("utf-8")
            run(["/usr/bin/mount", "-t", "tmpfs", "-o", "size=65536,mode=0700", "tmpfs", str(mountpoint)])
            tmpfs_mounted = True
            snapshot = mountpoint / "config"
            snapshot.write_text(
                f'[core]\n repositoryformatversion = 0\n bare = false\n'
                f'[remote "fixture"]\n url = "{url}"\n', encoding="utf-8"
            )
            run(["/usr/bin/mount", "-t", "tmpfs", "-o", "remount,ro", "tmpfs", str(mountpoint)])
            run(["/usr/bin/mount", "--bind", str(snapshot), str(repo / ".git/config")])
            config_mounted = True
            change = b"\n[arp]\n marker = changed\n"
            if reflink:
                change += b'\n[remote "fixture"]\n url = file:///fixture-not-used\n'
            if os.write(original_fd, change) != len(change):
                raise RuntimeError("Escrita incompleta na configuração da fixture.")
            if reflink:
                selected = run(["/usr/bin/git", "config", "--file", f"/proc/self/fd/{clone_fd}",
                                "--no-includes", "--get-all", "remote.fixture.url"],
                               pass_fds=(clone_fd,)).stdout.splitlines()
                if selected != [url.encode()]:
                    raise RuntimeError("A cópia da configuração mudou após captura.")
            if pinned:
                (repo / ".git").rename(repo / ".git-original")
                config_target = repo / ".git-original/config"
                index_path = repo / ".git-original/index"
                run(["/usr/bin/git", "init", "--initial-branch=main", "--template=", str(repo)])
                run(["/usr/bin/git", "-C", str(repo), "config", "--local", "arp.marker", "replacement"])
                git = ["/usr/bin/git", f"--git-dir=/proc/self/fd/{git_fd}", f"--work-tree={repo}"]
                inherited = (git_fd,)
            else:
                git = ["/usr/bin/git", "-C", str(repo)]
                inherited = ()
            result = run([*restricted, *git,
                          "-c", "core.hooksPath=/dev/null", "-c", "core.fsmonitor=false",
                          "fetch", "--no-tags", "--no-prune", "--no-recurse-submodules",
                          "--no-write-fetch-head", "--no-auto-maintenance", "--", "fixture",
                          "+refs/heads/*:refs/remotes/fixture/*"], check=False, pass_fds=inherited)
            if (result.returncode == 0) != (expected == "ok"):
                raise RuntimeError("Resultado de transporte divergente da fixture.")
            diagnostic = result.stderr.lower()
            if expected == "unknown-host" and b"host key verification failed" not in diagnostic:
                raise RuntimeError("A falha SSH não indicou host desconhecido.")
            if expected == "auth-denied" and not any(
                phrase in diagnostic for phrase in (
                    b"permission denied", b"authentication failed", b"could not read username"
                )
            ):
                raise RuntimeError("A falha não indicou recusa de autenticação.")
            if expected == "ok":
                value = run([*git, "rev-parse", "refs/remotes/fixture/main"], pass_fds=inherited)
                if value.stdout.decode().strip() != oid:
                    raise RuntimeError("A referência buscada diverge da fixture.")
            if run([*git, "rev-parse", "HEAD"], pass_fds=inherited).stdout != head:
                raise RuntimeError("HEAD da fixture foi alterado.")
            if index_path.read_bytes() != index or (repo / "fixture.txt").read_bytes() != file:
                raise RuntimeError("Índice ou arquivo da fixture foi alterado.")
            if pinned and (repo / ".git/refs/remotes/fixture/main").exists():
                raise RuntimeError("A referência foi gravada no diretório Git substituto.")
        finally:
            os.close(original_fd)
            os.close(git_fd)
            if clone_fd is not None:
                os.close(clone_fd)
            if config_mounted:
                run(["/usr/bin/umount", str(config_target)])
            if tmpfs_mounted:
                run(["/usr/bin/umount", str(mountpoint)])
    print("Prova de transporte com configuração montada concluída.", flush=True)


if __name__ == "__main__":
    main()
