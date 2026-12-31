#!/usr/bin/env python3
"""Probe FICLONE snapshots with concurrent writes to a disposable fixture."""

import argparse
import fcntl
import os
from pathlib import Path
import tempfile
import threading


FICLONE = 0x40049409  # Linux <linux/fs.h>
MAX_BYTES = 16384


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--directory", type=Path, required=True,
                        help="existing filesystem in which temporary fixtures will be created")
    args = parser.parse_args()
    if not args.directory.is_dir():
        parser.error("--directory must be an existing directory")
    with tempfile.TemporaryDirectory(prefix="arp-reflink-probe-", dir=args.directory) as temporary:
        root = Path(temporary)
        source = root / "source"
        before, after = b"A" * MAX_BYTES, b"B" * MAX_BYTES
        source.write_bytes(before)
        read_fd = os.open(source, os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC)
        write_fd = os.open(source, os.O_WRONLY | os.O_NOFOLLOW | os.O_CLOEXEC)
        stop = threading.Event()
        failures = []
        writes = [0]

        def writer():
            try:
                while not stop.is_set():
                    data = before if writes[0] % 2 == 0 else after
                    if os.pwrite(write_fd, data, 0) != len(data):
                        raise RuntimeError("Escrita incompleta na fixture.")
                    writes[0] += 1
            except Exception as error:
                failures.append(error)
                stop.set()

        thread = threading.Thread(target=writer)
        thread.start()
        final_clone = None
        try:
            for _ in range(100):
                clone_fd = os.open(root, os.O_TMPFILE | os.O_RDWR | os.O_CLOEXEC, 0o600)
                try:
                    fcntl.ioctl(clone_fd, FICLONE, read_fd)
                    content = os.pread(clone_fd, MAX_BYTES + 1, 0)
                    if content not in (before, after):
                        raise RuntimeError("A cópia da fixture contém estado parcial.")
                finally:
                    os.close(clone_fd)
            final_clone = os.open(root, os.O_TMPFILE | os.O_RDWR | os.O_CLOEXEC, 0o600)
            fcntl.ioctl(final_clone, FICLONE, read_fd)
            captured = os.pread(final_clone, MAX_BYTES + 1, 0)
            if captured not in (before, after) or os.fstat(final_clone).st_nlink != 0:
                raise RuntimeError("Cópia anônima inconsistente na fixture.")
            stop.set()
            thread.join(timeout=10)
            if thread.is_alive() or failures:
                raise RuntimeError("O escritor da fixture não terminou corretamente.")
            replacement = after if captured == before else before
            if os.pwrite(write_fd, replacement, 0) != len(replacement):
                raise RuntimeError("Escrita posterior incompleta na fixture.")
            if os.pread(final_clone, MAX_BYTES + 1, 0) != captured:
                raise RuntimeError("A cópia anônima mudou após a escrita no original.")
        finally:
            stop.set()
            thread.join(timeout=10)
            if final_clone is not None:
                os.close(final_clone)
            os.close(read_fd)
            os.close(write_fd)
        if thread.is_alive():
            raise RuntimeError("O escritor da fixture não terminou.")
        if failures:
            raise RuntimeError("Falha no escritor da fixture.") from failures[0]
        if writes[0] == 0:
            raise RuntimeError("A fixture não executou escritas concorrentes.")
        print(f"100 clones consistentes; {writes[0]} escritas da fixture.")


if __name__ == "__main__":
    main()
