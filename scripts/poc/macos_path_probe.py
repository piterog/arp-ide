"""Experimento de descritores para fixtures; não fornece segurança ao ArP.

Percorrer com openat não impede que um diretório aberto seja movido para fora
da raiz. Este módulo serve apenas para medir primitivas em Linux e macOS.
"""

import os
import stat


def parent_entry_matches(parent_fd: int, name: str, opened_fd: int) -> bool:
    """Compara uma entrada e um fd; resultado não impede mudanças posteriores."""
    if not name or name in (".", "..") or "/" in name or "\0" in name:
        raise ValueError("componente inválido")
    try:
        current = os.stat(name, dir_fd=parent_fd, follow_symlinks=False)
    except FileNotFoundError:
        return False
    opened = os.fstat(opened_fd)
    return (
        stat.S_ISDIR(current.st_mode)
        and stat.S_ISDIR(opened.st_mode)
        and (current.st_dev, current.st_ino) == (opened.st_dev, opened.st_ino)
    )


def open_fixture_file(root_fd: int, relative_path: str) -> int:
    """Abre arquivo regular em fixture, sem seguir links; chamador fecha o fd."""
    if not relative_path or relative_path.startswith("/") or "\0" in relative_path:
        raise ValueError("caminho relativo inválido")
    components = relative_path.split("/")
    if any(component in ("", ".", "..") for component in components):
        raise ValueError("componente inválido")
    if not hasattr(os, "O_NOFOLLOW") or not hasattr(os, "O_DIRECTORY"):
        raise NotImplementedError("primitivas de descritor indisponíveis")

    root_device = os.fstat(root_fd).st_dev
    current_fd = os.dup(root_fd)
    try:
        for component in components[:-1]:
            next_fd = os.open(
                component,
                os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC,
                dir_fd=current_fd,
            )
            try:
                if os.fstat(next_fd).st_dev != root_device:
                    raise OSError("outro dispositivo")
            except BaseException:
                os.close(next_fd)
                raise
            os.close(current_fd)
            current_fd = next_fd

        file_fd = os.open(
            components[-1],
            os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC,
            dir_fd=current_fd,
        )
        try:
            metadata = os.fstat(file_fd)
            if metadata.st_dev != root_device or not stat.S_ISREG(metadata.st_mode):
                raise OSError("arquivo não regular ou outro dispositivo")
            if metadata.st_nlink != 1:
                raise OSError("arquivo com múltiplos links")
        except BaseException:
            os.close(file_fd)
            raise
        return file_fd
    finally:
        os.close(current_fd)
