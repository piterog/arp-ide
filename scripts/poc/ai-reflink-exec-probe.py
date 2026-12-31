#!/usr/bin/env python3
"""Probe direct execution of an anonymous reflink using a synthetic script."""

import argparse
import errno
import fcntl
import json
import os
from pathlib import Path
import subprocess
import tempfile


FICLONE = 0x40049409  # Linux <linux/fs.h>


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--directory", type=Path, required=True)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    if not args.directory.is_dir():
        parser.error("--directory must be an existing directory")
    before_descriptors = len(list(Path("/proc/self/fd").iterdir()))
    temporary = None
    with tempfile.TemporaryDirectory(prefix="arp-ai-reflink-exec-", dir=args.directory) as temporary:
        root = Path(temporary)
        source = root / "synthetic-tool"
        source.write_bytes(b'#!/bin/sh\nprintf "fixture-original\\n"\n')
        source.chmod(0o700)
        source_fd = os.open(source, os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC)
        clone_fd = os.open(root, os.O_TMPFILE | os.O_RDWR | os.O_CLOEXEC, 0o600)
        read_fd = None
        try:
            fcntl.ioctl(clone_fd, FICLONE, source_fd)
            os.fchmod(clone_fd, 0o500)
            read_fd = os.open(f"/proc/self/fd/{clone_fd}", os.O_RDONLY | os.O_CLOEXEC)
            os.close(clone_fd)
            clone_fd = None
            source.write_bytes(b'#!/bin/sh\nprintf "fixture-changed\\n"\n')
            result = subprocess.run(
                [f"/proc/self/fd/{read_fd}"], env={"PATH": "/usr/bin:/bin", "HOME": str(root)},
                cwd=root, pass_fds=(read_fd,), check=True, capture_output=True, timeout=10,
            )
            if result.stdout != b"fixture-original\n":
                raise RuntimeError("A execução não usou o snapshot sintético.")
            try:
                os.pwrite(read_fd, b"x", 0)
            except OSError as error:
                if error.errno != errno.EBADF:
                    raise
            else:
                raise RuntimeError("O descritor de leitura aceitou escrita.")
            # The owner can still change inode permissions: O_RDONLY alone is not a seal.
            os.fchmod(read_fd, 0o700)
            writable_fd = os.open(f"/proc/self/fd/{read_fd}", os.O_WRONLY | os.O_CLOEXEC)
            try:
                changed = b'#!/bin/sh\nprintf "fixture-altered\\n"\n'
                if os.pwrite(writable_fd, changed, 0) != len(changed):
                    raise RuntimeError("Escrita sintética incompleta.")
                os.ftruncate(writable_fd, len(changed))
            finally:
                os.close(writable_fd)
            changed_result = subprocess.run(
                [f"/proc/self/fd/{read_fd}"], env={"PATH": "/usr/bin:/bin", "HOME": str(root)},
                cwd=root, pass_fds=(read_fd,), check=True, capture_output=True, timeout=10,
            )
            if changed_result.stdout != b"fixture-altered\n":
                raise RuntimeError("O controle negativo não observou a alteração do inode.")
            result = {"syntheticOnly": True, "sourceSnapshotPreserved": True,
                      "readOnlyDescriptorImmutable": False, "ownerReopenedAndChangedInode": True,
                      "sameDescriptorExecutedChangedBytes": True}
            print(json.dumps(result) if args.json else
                  "Reflink preservou a origem, mas O_RDONLY não impediu trocar os bytes executados.")
        finally:
            if read_fd is not None:
                os.close(read_fd)
            if clone_fd is not None:
                os.close(clone_fd)
            os.close(source_fd)

    assert temporary is not None and not Path(temporary).exists()
    assert len(list(Path("/proc/self/fd").iterdir())) == before_descriptors


if __name__ == "__main__":
    main()
