#!/usr/bin/env python3
"""Test a private mount namespace using only disposable regular files.

This is a platform probe, not an ArP sandbox or a complete security test.
"""

import os
import fcntl
import ctypes
import errno
import select
import signal
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import unittest


def child(snapshot: Path, original: Path) -> None:
    fd = os.open(original, os.O_WRONLY)
    try:
        subprocess.run(
            ["/usr/bin/mount", "--bind", str(snapshot), str(original)],
            check=True,
            capture_output=True,
            timeout=10,
        )
        if original.read_text(encoding="utf-8") != "private fixture\n":
            raise RuntimeError("a montagem não apresentou a cópia privada")
        if os.pwrite(fd, b"changed original\n", 0) != len(b"changed original\n"):
            raise RuntimeError("escrita incompleta na fixture original")
        if original.read_text(encoding="utf-8") != "private fixture\n":
            raise RuntimeError("a alteração no original ficou visível na montagem")
    finally:
        os.close(fd)


def git_child(snapshot: Path, repo: Path) -> None:
    original = repo / ".git/config"
    fd = os.open(original, os.O_WRONLY | os.O_APPEND)
    env = {
        "PATH": "/usr/bin:/bin",
        "HOME": str(repo.parent),
        "GIT_CONFIG_NOSYSTEM": "1",
        "GIT_CONFIG_GLOBAL": "/dev/null",
    }
    try:
        subprocess.run(
            ["/usr/bin/mount", "--bind", str(snapshot), str(original)],
            check=True,
            capture_output=True,
            timeout=10,
        )

        def value() -> bytes:
            return subprocess.run(
                ["/usr/bin/git", "-C", str(repo), "config", "--local", "--get", "arp.marker"],
                env=env,
                check=True,
                capture_output=True,
                timeout=10,
            ).stdout

        if value() != b"private\n":
            raise RuntimeError("Git não leu a configuração montada")
        change = b"\n[arp]\n marker = changed\n"
        if os.write(fd, change) != len(change):
            raise RuntimeError("escrita incompleta na configuração original")
        if value() != b"private\n":
            raise RuntimeError("Git leu uma mudança na configuração original")
    finally:
        os.close(fd)


def sealed_child(repo: Path) -> None:
    original = repo / ".git/config"
    fd = os.memfd_create("arp-config-probe", os.MFD_ALLOW_SEALING)
    try:
        content = b"[arp]\n marker = sealed\n"
        if os.write(fd, content) != len(content):
            raise RuntimeError("escrita incompleta na configuração temporária")
        seals = fcntl.F_SEAL_WRITE | fcntl.F_SEAL_GROW | fcntl.F_SEAL_SHRINK | fcntl.F_SEAL_SEAL
        fcntl.fcntl(fd, fcntl.F_ADD_SEALS, seals)
        libc = ctypes.CDLL(None, use_errno=True)
        mount = libc.mount
        mount.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p,
                          ctypes.c_ulong, ctypes.c_char_p]
        mount.restype = ctypes.c_int
        if mount(os.fsencode(f"/proc/self/fd/{fd}"), os.fsencode(original), None, 4096, None):
            error = ctypes.get_errno()
            raise OSError(error, os.strerror(error))
        env = {"PATH": "/usr/bin:/bin", "HOME": str(repo.parent),
               "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null"}
        output = subprocess.run(
            ["/usr/bin/git", "-C", str(repo), "config", "--local", "--get", "arp.marker"],
            env=env, check=True, capture_output=True, timeout=10,
        ).stdout
        if output != b"sealed\n":
            raise RuntimeError("Git não leu a configuração selada")
        try:
            os.pwrite(fd, b"x", 0)
        except PermissionError:
            pass
        else:
            raise RuntimeError("a configuração selada aceitou escrita")
    finally:
        os.close(fd)


def readonly_tmpfs_child(repo: Path, mountpoint: Path, remote: Path) -> None:
    original = repo / ".git/config"
    fd = os.open(original, os.O_WRONLY | os.O_APPEND)
    try:
        subprocess.run(
            ["/usr/bin/mount", "-t", "tmpfs", "-o", "size=65536,mode=0700", "tmpfs", str(mountpoint)],
            check=True, capture_output=True, timeout=10,
        )
        snapshot = mountpoint / "config"
        # The fixture path is generated under tempfile and is not a credential.
        # Feed the destination through the mounted config, never through Git argv.
        snapshot.write_text(
            f'[arp]\n marker = readonly\n[remote "fixture"]\n url = {remote}\n',
            encoding="utf-8",
        )
        remount = subprocess.run(
            ["/usr/bin/mount", "-t", "tmpfs", "-o", "remount,ro", "tmpfs", str(mountpoint)],
            capture_output=True, timeout=10,
        )
        if remount.returncode:
            raise RuntimeError(remount.stderr.decode(errors="replace"))
        subprocess.run(
            ["/usr/bin/mount", "--bind", str(snapshot), str(original)],
            check=True, capture_output=True, timeout=10,
        )
        change = (b'\n[arp]\n marker = changed\n[remote "fixture"]\n'
                  b' url = /nonexistent-arp-fixture.git\n')
        if os.write(fd, change) != len(change):
            raise RuntimeError("escrita incompleta na configuração original")
        env = {"PATH": "/usr/bin:/bin", "HOME": str(repo.parent),
               "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null"}
        restricted = ["/usr/bin/setpriv", "--bounding-set=-all", "--inh-caps=-all",
                      "--ambient-caps=-all", "--no-new-privs"]
        status = subprocess.run(
            [*restricted, sys.executable, "-c", "print(open('/proc/self/status').read())"],
            env=env, check=True, capture_output=True, timeout=10, text=True,
        ).stdout
        lines = dict(line.split(":", 1) for line in status.splitlines() if ":" in line)
        if int(lines["CapEff"].strip(), 16) or int(lines["CapPrm"].strip(), 16):
            raise RuntimeError("o processo de fixture reteve capacidades")
        if lines["NoNewPrivs"].strip() != "1":
            raise RuntimeError("no_new_privs não foi aplicado")
        remount_attempt = subprocess.run(
            [*restricted, "/usr/bin/mount", "-t", "tmpfs", "-o", "remount,rw",
             "tmpfs", str(mountpoint)],
            env=env, capture_output=True, timeout=10,
        )
        if remount_attempt.returncode == 0:
            raise RuntimeError("o processo sem capacidades conseguiu remontar o tmpfs")
        output = subprocess.run(
            [*restricted, "/usr/bin/git", "-C", str(repo), "config", "--local", "--get", "arp.marker"],
            env=env, check=True, capture_output=True, timeout=10,
        ).stdout
        if output != b"readonly\n":
            raise RuntimeError("Git não leu a configuração no tmpfs somente de leitura")
        subprocess.run(
            [*restricted, "/usr/bin/git", "-C", str(repo), "fetch", "--no-tags", "--no-write-fetch-head",
             "--", "fixture", "+refs/heads/main:refs/remotes/fixture/main"],
            env={**env, "GIT_ALLOW_PROTOCOL": "file", "GIT_TERMINAL_PROMPT": "0"},
            check=True, capture_output=True, timeout=10,
        )
        try:
            unexpected_fd = os.open(snapshot, os.O_WRONLY)
        except OSError as error:
            if error.errno != errno.EROFS:
                raise
        else:
            os.close(unexpected_fd)
            raise RuntimeError("a configuração no tmpfs aceitou escrita")
    finally:
        os.close(fd)


def pinned_gitdir_child(repo: Path, mountpoint: Path) -> None:
    git_dir = repo / ".git"
    git_fd = os.open(git_dir, os.O_RDONLY | os.O_DIRECTORY)
    env = {"PATH": "/usr/bin:/bin", "HOME": str(repo.parent),
           "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null"}
    try:
        subprocess.run(
            ["/usr/bin/mount", "-t", "tmpfs", "-o", "size=65536,mode=0700", "tmpfs", str(mountpoint)],
            check=True, capture_output=True, timeout=10,
        )
        snapshot = mountpoint / "config"
        snapshot.write_text("[arp]\n marker = pinned\n", encoding="utf-8")
        subprocess.run(
            ["/usr/bin/mount", "-t", "tmpfs", "-o", "remount,ro", "tmpfs", str(mountpoint)],
            check=True, capture_output=True, timeout=10,
        )
        subprocess.run(
            ["/usr/bin/mount", "--bind", str(snapshot), str(git_dir / "config")],
            check=True, capture_output=True, timeout=10,
        )
        git_dir.rename(repo / ".git-original")
        subprocess.run(
            ["/usr/bin/git", "init", "--template=", str(repo)],
            env=env, check=True, capture_output=True, timeout=10,
        )
        subprocess.run(
            ["/usr/bin/git", "-C", str(repo), "config", "--local", "arp.marker", "replacement"],
            env=env, check=True, capture_output=True, timeout=10,
        )
        output = subprocess.run(
            ["/usr/bin/setpriv", "--bounding-set=-all", "--inh-caps=-all", "--ambient-caps=-all",
             "--no-new-privs", "/usr/bin/git", f"--git-dir=/proc/self/fd/{git_fd}",
             f"--work-tree={repo}", "config", "--local", "--get", "arp.marker"],
            pass_fds=(git_fd,), env=env, check=True, capture_output=True, timeout=10,
        ).stdout
        if output != b"pinned\n":
            raise RuntimeError("Git não permaneceu vinculado ao diretório fixado")
    finally:
        os.close(git_fd)


def cleanup_child(mountpoint: Path) -> None:
    subprocess.run(
        ["/usr/bin/mount", "-t", "tmpfs", "-o", "size=65536,mode=0700", "tmpfs", str(mountpoint)],
        check=True, capture_output=True, timeout=10,
    )
    (mountpoint / "fixture").write_text("temporary\n", encoding="utf-8")
    print(f"ready {os.getpid()}", flush=True)
    signal.pause()


def private_tmpfs_child(mountpoint: Path) -> None:
    subprocess.run(
        ["/usr/bin/mount", "-t", "tmpfs", "-o", "size=65536,mode=0700", "tmpfs", str(mountpoint)],
        check=True, capture_output=True, timeout=10,
    )
    (mountpoint / "fixture").write_text("private fixture\n", encoding="utf-8")
    subprocess.run(
        ["/usr/bin/mount", "-t", "tmpfs", "-o", "remount,ro", "tmpfs", str(mountpoint)],
        check=True, capture_output=True, timeout=10,
    )
    libc = ctypes.CDLL(None, use_errno=True)
    prctl = libc.prctl
    prctl.argtypes = [ctypes.c_int, ctypes.c_ulong, ctypes.c_ulong, ctypes.c_ulong, ctypes.c_ulong]
    prctl.restype = ctypes.c_int
    if prctl(4, 0, 0, 0, 0):  # PR_SET_DUMPABLE
        error = ctypes.get_errno()
        raise OSError(error, os.strerror(error))
    print(f"ready {os.getpid()}", flush=True)
    signal.pause()


class PrivateMountProbe(unittest.TestCase):
    def test_private_bind_hides_changes_to_original_file(self):
        with tempfile.TemporaryDirectory(prefix="arp-config-mount-probe-") as temporary:
            root = Path(temporary)
            snapshot, original = root / "snapshot", root / "original"
            snapshot.write_text("private fixture\n", encoding="utf-8")
            original.write_text("original fixture\n", encoding="utf-8")
            result = subprocess.run(
                [
                    "/usr/bin/unshare",
                    "--user",
                    "--map-root-user",
                    "--mount",
                    "--propagation",
                    "private",
                    "--fork",
                    sys.executable,
                    str(Path(__file__).resolve()),
                    "--child",
                    str(snapshot),
                    str(original),
                ],
                capture_output=True,
                timeout=15,
            )
            self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
            self.assertEqual(original.read_text(encoding="utf-8"), "changed original\n")
            self.assertEqual(snapshot.read_text(encoding="utf-8"), "private fixture\n")

    def test_git_reads_mounted_config_after_original_changes(self):
        with tempfile.TemporaryDirectory(prefix="arp-git-config-mount-probe-") as temporary:
            root = Path(temporary)
            repo, snapshot = root / "repo", root / "snapshot"
            subprocess.run(
                ["/usr/bin/git", "init", "--template=", str(repo)],
                env={"PATH": "/usr/bin:/bin", "HOME": str(root),
                     "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null"},
                check=True,
                capture_output=True,
                timeout=10,
            )
            snapshot.write_text("[arp]\n marker = private\n", encoding="utf-8")
            result = subprocess.run(
                ["/usr/bin/unshare", "--user", "--map-root-user", "--mount",
                 "--propagation", "private", "--fork", sys.executable,
                 str(Path(__file__).resolve()), "--git-child", str(snapshot), str(repo)],
                capture_output=True,
                timeout=15,
            )
            self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
            self.assertIn("marker = changed", (repo / ".git/config").read_text(encoding="utf-8"))
            self.assertEqual(snapshot.read_text(encoding="utf-8"), "[arp]\n marker = private\n")

    def probe_git_reads_a_sealed_configuration_mount(self):
        with tempfile.TemporaryDirectory(prefix="arp-git-sealed-mount-probe-") as temporary:
            root = Path(temporary)
            repo = root / "repo"
            subprocess.run(
                ["/usr/bin/git", "init", "--template=", str(repo)],
                env={"PATH": "/usr/bin:/bin", "HOME": str(root),
                     "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null"},
                check=True, capture_output=True, timeout=10,
            )
            original = (repo / ".git/config").read_bytes()
            result = subprocess.run(
                ["/usr/bin/unshare", "--user", "--map-root-user", "--mount",
                 "--propagation", "private", "--fork", sys.executable,
                 str(Path(__file__).resolve()), "--sealed-child", str(repo)],
                capture_output=True, timeout=15,
            )
            self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
            self.assertEqual((repo / ".git/config").read_bytes(), original)

    def test_git_reads_readonly_tmpfs_config_after_original_changes(self):
        with tempfile.TemporaryDirectory(prefix="arp-git-readonly-mount-probe-") as temporary:
            root = Path(temporary)
            repo, mountpoint, remote = root / "repo", root / "private", root / "remote.git"
            mountpoint.mkdir()
            env = {"PATH": "/usr/bin:/bin", "HOME": str(root),
                   "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
                   "GIT_AUTHOR_NAME": "ArP fixture", "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
                   "GIT_COMMITTER_NAME": "ArP fixture", "GIT_COMMITTER_EMAIL": "fixture@example.invalid"}

            def git(*args):
                return subprocess.run(["/usr/bin/git", *args], env=env, check=True,
                                      capture_output=True, timeout=10).stdout

            git("init", "--bare", "--initial-branch=main", "--template=", str(remote))
            subprocess.run(
                ["/usr/bin/git", "init", "--initial-branch=main", "--template=", str(repo)],
                env=env,
                check=True, capture_output=True, timeout=10,
            )
            (repo / "fixture.txt").write_text("fixture\n", encoding="utf-8")
            git("-C", str(repo), "add", "fixture.txt")
            git("-C", str(repo), "commit", "-m", "fixture")
            before = git("-C", str(repo), "rev-parse", "HEAD")
            index = (repo / ".git/index").read_bytes()
            git("-C", str(repo), "push", str(remote), "HEAD:refs/heads/main")
            result = subprocess.run(
                ["/usr/bin/unshare", "--user", "--map-current-user", "--keep-caps", "--mount",
                 "--propagation", "private", "--fork", sys.executable,
                 str(Path(__file__).resolve()), "--readonly-child", str(repo), str(mountpoint), str(remote)],
                capture_output=True, timeout=15,
            )
            self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
            self.assertIn("marker = changed", (repo / ".git/config").read_text(encoding="utf-8"))
            self.assertIn("/nonexistent-arp-fixture.git", (repo / ".git/config").read_text(encoding="utf-8"))
            self.assertEqual(list(mountpoint.iterdir()), [])
            self.assertEqual(git("-C", str(repo), "rev-parse", "refs/remotes/fixture/main"), before)
            self.assertEqual(git("-C", str(repo), "rev-parse", "HEAD"), before)
            self.assertEqual((repo / ".git/index").read_bytes(), index)
            self.assertEqual((repo / "fixture.txt").read_text(encoding="utf-8"), "fixture\n")

    def test_git_dir_descriptor_survives_replacing_its_path(self):
        with tempfile.TemporaryDirectory(prefix="arp-git-pinned-dir-probe-") as temporary:
            root = Path(temporary)
            repo, mountpoint = root / "repo", root / "private"
            mountpoint.mkdir()
            env = {"PATH": "/usr/bin:/bin", "HOME": str(root),
                   "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null"}
            subprocess.run(
                ["/usr/bin/git", "init", "--template=", str(repo)], env=env,
                check=True, capture_output=True, timeout=10,
            )
            result = subprocess.run(
                ["/usr/bin/unshare", "--user", "--map-current-user", "--keep-caps", "--mount",
                 "--propagation", "private", "--fork", sys.executable,
                 str(Path(__file__).resolve()), "--pinned-child", str(repo), str(mountpoint)],
                capture_output=True, timeout=15,
            )
            self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
            self.assertTrue((repo / ".git-original/config").is_file())
            self.assertTrue((repo / ".git/config").is_file())
            self.assertEqual(list(mountpoint.iterdir()), [])

    def test_interrupted_child_stops_and_mount_stays_private(self):
        with tempfile.TemporaryDirectory(prefix="arp-git-mount-cleanup-probe-") as temporary:
            mountpoint = Path(temporary) / "private"
            mountpoint.mkdir()
            process = subprocess.Popen(
                ["/usr/bin/unshare", "--user", "--map-current-user", "--keep-caps", "--mount",
                 "--propagation", "private", "--fork", "--kill-child", sys.executable,
                 str(Path(__file__).resolve()), "--cleanup-child", str(mountpoint)],
                stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, start_new_session=True,
            )
            try:
                if process.stdout is None or not select.select([process.stdout], [], [], 10)[0]:
                    raise RuntimeError("a fixture não confirmou a montagem no prazo")
                ready = process.stdout.readline().strip().split()
                self.assertEqual(len(ready), 2)
                self.assertEqual(ready[0], "ready")
                child_pid = int(ready[1])
                self.assertEqual(list(mountpoint.iterdir()), [])
            finally:
                try:
                    os.killpg(process.pid, signal.SIGTERM)
                except ProcessLookupError:
                    pass
                process.communicate(timeout=10)
            deadline = time.monotonic() + 5
            namespace_path = Path(f"/proc/{child_pid}/ns/mnt")
            while namespace_path.exists() and time.monotonic() < deadline:
                time.sleep(0.01)
            self.assertFalse(namespace_path.exists(), "processo de fixture ainda mantém namespace")
            self.assertEqual(list(mountpoint.iterdir()), [])

    def probe_nondumpable_child_hides_private_mount_from_parent(self):
        with tempfile.TemporaryDirectory(prefix="arp-git-mount-privacy-probe-") as temporary:
            mountpoint = Path(temporary) / "private"
            mountpoint.mkdir()
            process = subprocess.Popen(
                ["/usr/bin/unshare", "--user", "--map-current-user", "--keep-caps", "--mount",
                 "--propagation", "private", "--fork", "--kill-child", sys.executable,
                 str(Path(__file__).resolve()), "--privacy-child", str(mountpoint)],
                stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, start_new_session=True,
            )
            try:
                if process.stdout is None or not select.select([process.stdout], [], [], 10)[0]:
                    raise RuntimeError("a fixture não confirmou a montagem no prazo")
                ready = process.stdout.readline().strip().split()
                self.assertEqual(len(ready), 2)
                self.assertEqual(ready[0], "ready")
                child_pid = int(ready[1])
                visible_path = Path(f"/proc/{child_pid}/root") / str(mountpoint).lstrip("/") / "fixture"
                with self.assertRaises(PermissionError):
                    visible_path.read_text(encoding="utf-8")
            finally:
                try:
                    os.killpg(process.pid, signal.SIGTERM)
                except ProcessLookupError:
                    pass
                process.communicate(timeout=10)
            self.assertEqual(list(mountpoint.iterdir()), [])

    def test_private_readonly_mount_rejects_parent_write_when_visible(self):
        with tempfile.TemporaryDirectory(prefix="arp-git-mount-readonly-probe-") as temporary:
            mountpoint = Path(temporary) / "private"
            mountpoint.mkdir()
            process = subprocess.Popen(
                ["/usr/bin/unshare", "--user", "--map-current-user", "--keep-caps", "--mount",
                 "--propagation", "private", "--fork", "--kill-child", sys.executable,
                 str(Path(__file__).resolve()), "--privacy-child", str(mountpoint)],
                stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, start_new_session=True,
            )
            try:
                if process.stdout is None or not select.select([process.stdout], [], [], 10)[0]:
                    raise RuntimeError("a fixture não confirmou a montagem no prazo")
                ready = process.stdout.readline().strip().split()
                self.assertEqual(len(ready), 2)
                self.assertEqual(ready[0], "ready")
                child_pid = int(ready[1])
                visible_path = Path(f"/proc/{child_pid}/root") / str(mountpoint).lstrip("/") / "fixture"
                try:
                    self.assertEqual(visible_path.read_text(encoding="utf-8"), "private fixture\n")
                except PermissionError:
                    print("Acesso de leitura do processo pai recusado.")
                else:
                    print("Acesso de leitura do processo pai permitido; verificando escrita.")
                    with self.assertRaises(OSError) as error:
                        os.open(visible_path, os.O_WRONLY)
                    self.assertIn(error.exception.errno, (errno.EROFS, errno.EACCES, errno.EPERM))
            finally:
                try:
                    os.killpg(process.pid, signal.SIGTERM)
                except ProcessLookupError:
                    pass
                process.communicate(timeout=10)
            self.assertEqual(list(mountpoint.iterdir()), [])


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "--child":
        child(Path(sys.argv[2]), Path(sys.argv[3]))
    elif len(sys.argv) == 4 and sys.argv[1] == "--git-child":
        git_child(Path(sys.argv[2]), Path(sys.argv[3]))
    elif len(sys.argv) == 3 and sys.argv[1] == "--sealed-child":
        sealed_child(Path(sys.argv[2]))
    elif len(sys.argv) == 5 and sys.argv[1] == "--readonly-child":
        readonly_tmpfs_child(Path(sys.argv[2]), Path(sys.argv[3]), Path(sys.argv[4]))
    elif len(sys.argv) == 4 and sys.argv[1] == "--pinned-child":
        pinned_gitdir_child(Path(sys.argv[2]), Path(sys.argv[3]))
    elif len(sys.argv) == 3 and sys.argv[1] == "--cleanup-child":
        cleanup_child(Path(sys.argv[2]))
    elif len(sys.argv) == 3 and sys.argv[1] == "--privacy-child":
        private_tmpfs_child(Path(sys.argv[2]))
    elif sys.argv[1:] == ["--probe-sealed"]:
        suite = unittest.TestSuite([PrivateMountProbe("probe_git_reads_a_sealed_configuration_mount")])
        result = unittest.TextTestRunner(verbosity=2).run(suite)
        sys.exit(0 if result.wasSuccessful() else 1)
    elif sys.argv[1:] == ["--probe-proc-privacy"]:
        suite = unittest.TestSuite([PrivateMountProbe("probe_nondumpable_child_hides_private_mount_from_parent")])
        result = unittest.TextTestRunner(verbosity=2).run(suite)
        sys.exit(0 if result.wasSuccessful() else 1)
    else:
        unittest.main()
