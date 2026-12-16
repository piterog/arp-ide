use std::{
    fmt,
    fs::File,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

#[cfg(target_os = "linux")]
use std::{os::fd::OwnedFd, path::Component};

#[cfg(target_os = "linux")]
use rustix::{
    fs::{
        AtFlags, CWD, FileType, Mode, OFlags, ResolveFlags, fchmod, fstat, fsync, openat, openat2,
        renameat, unlinkat,
    },
    io::Errno,
    path::DecInt,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathError {
    InvalidRoot,
    InvalidRelativePath,
    RestrictedResolution,
    NotRegularFile,
    ResolutionUnavailable,
    Io(ErrorKind),
}

impl fmt::Display for PathError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidRoot => "A raiz do workspace deve ser um diretório absoluto válido.",
            Self::InvalidRelativePath => "O caminho do arquivo deve ser relativo ao workspace.",
            Self::RestrictedResolution => "A resolução do caminho foi bloqueada no workspace.",
            Self::NotRegularFile => "O caminho deve apontar para um arquivo regular.",
            Self::ResolutionUnavailable => "A resolução segura de caminhos está indisponível.",
            Self::Io(_) => "O sistema não conseguiu abrir o caminho do workspace.",
        })
    }
}

impl std::error::Error for PathError {}

pub(crate) struct WorkspaceRoot {
    path: PathBuf,
    #[cfg(target_os = "linux")]
    handle: OwnedFd,
}

impl WorkspaceRoot {
    #[cfg(target_os = "linux")]
    pub(crate) fn directory_handle(&self) -> Result<File, PathError> {
        self.handle
            .try_clone()
            .map(File::from)
            .map_err(|error| PathError::Io(error.kind()))
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn identity(&self) -> Result<(u64, u64), PathError> {
        let stat = fstat(&self.handle).map_err(io_error)?;
        Ok((stat.st_dev as u64, stat.st_ino as u64))
    }

    #[cfg(not(target_os = "linux"))]
    pub(crate) fn identity(&self) -> Result<(u64, u64), PathError> {
        Err(PathError::ResolutionUnavailable)
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn open(path: PathBuf) -> Result<Self, PathError> {
        if !path.is_absolute() || path.as_os_str().as_encoded_bytes().contains(&0) {
            return Err(PathError::InvalidRoot);
        }
        let handle = openat2(
            CWD,
            &path,
            OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
            ResolveFlags::NO_SYMLINKS,
        )
        .map_err(|error| match error {
            Errno::NOTDIR => PathError::InvalidRoot,
            other => resolution_error(other),
        })?;
        Ok(Self { path, handle })
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn open_file(&self, path: &Path) -> Result<File, PathError> {
        validate_relative_path(path)?;

        let target = openat2(
            &self.handle,
            path,
            OFlags::PATH | OFlags::CLOEXEC,
            Mode::empty(),
            ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
        )
        .map_err(resolution_error)?;
        let metadata = fstat(&target).map_err(io_error)?;
        if FileType::from_raw_mode(metadata.st_mode) != FileType::RegularFile {
            return Err(PathError::NotRegularFile);
        }

        // Reopen the pinned regular file through the process's verified procfs
        // directory. The caller's path is resolved only once.
        let process_fds = rustix_linux_procfs::proc_self_fd().map_err(io_error)?;
        let read_handle = openat(
            process_fds,
            DecInt::from_fd(&target),
            OFlags::RDONLY | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(io_error)?;
        Ok(File::from(read_handle))
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn atomic_replace_file(
        &self,
        path: &Path,
        bytes: &[u8],
        mode: u32,
    ) -> Result<(), PathError> {
        validate_relative_path(path)?;
        let filename = path
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .ok_or(PathError::InvalidRelativePath)?;
        let parent_path = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty());
        let parent = match parent_path {
            Some(parent) => openat2(
                &self.handle,
                parent,
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
                Mode::empty(),
                ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
            )
            .map_err(resolution_error)?,
            None => openat2(
                &self.handle,
                ".",
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
                Mode::empty(),
                ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
            )
            .map_err(resolution_error)?,
        };

        let temp_name = format!(".arp-{}.tmp", uuid::Uuid::new_v4().simple());
        let temp_fd = openat(
            &parent,
            &temp_name,
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC | OFlags::NOFOLLOW,
            Mode::from_raw_mode(0o600),
        )
        .map_err(io_error)?;
        let mut cleanup = TemporaryFile {
            parent: &parent,
            name: &temp_name,
            committed: false,
        };
        let mut temp_file = File::from(temp_fd);
        let write_result = (|| {
            temp_file
                .write_all(bytes)
                .map_err(|error| PathError::Io(error.kind()))?;
            temp_file
                .sync_all()
                .map_err(|error| PathError::Io(error.kind()))?;
            fchmod(&temp_file, Mode::from_raw_mode(mode & 0o777)).map_err(io_error)?;
            temp_file
                .sync_all()
                .map_err(|error| PathError::Io(error.kind()))?;
            Ok(())
        })();
        drop(temp_file);
        if let Err(error) = write_result {
            cleanup.remove()?;
            return Err(error);
        }
        if let Err(error) = renameat(&parent, &temp_name, &parent, filename) {
            cleanup.remove()?;
            return Err(io_error(error));
        }
        cleanup.committed = true;
        fsync(&parent).map_err(io_error)?;
        Ok(())
    }

    #[cfg(not(target_os = "linux"))]
    pub(crate) fn open(_path: PathBuf) -> Result<Self, PathError> {
        Err(PathError::ResolutionUnavailable)
    }

    #[cfg(not(target_os = "linux"))]
    pub(crate) fn open_file(&self, _path: &Path) -> Result<File, PathError> {
        Err(PathError::ResolutionUnavailable)
    }

    #[cfg(not(target_os = "linux"))]
    pub(crate) fn atomic_replace_file(
        &self,
        _path: &Path,
        _bytes: &[u8],
        _mode: u32,
    ) -> Result<(), PathError> {
        Err(PathError::ResolutionUnavailable)
    }
}

#[cfg(target_os = "linux")]
fn validate_relative_path(path: &Path) -> Result<(), PathError> {
    if path.as_os_str().is_empty()
        || path.as_os_str().as_encoded_bytes().contains(&0)
        || path.components().any(|component| {
            matches!(
                component,
                Component::Prefix(_) | Component::RootDir | Component::ParentDir
            )
        })
    {
        return Err(PathError::InvalidRelativePath);
    }
    Ok(())
}

#[cfg(target_os = "linux")]
struct TemporaryFile<'a> {
    parent: &'a OwnedFd,
    name: &'a str,
    committed: bool,
}

#[cfg(target_os = "linux")]
impl TemporaryFile<'_> {
    fn remove(&mut self) -> Result<(), PathError> {
        if self.committed {
            return Ok(());
        }
        match unlinkat(self.parent, self.name, AtFlags::empty()) {
            Ok(()) | Err(Errno::NOENT) => {
                self.committed = true;
                Ok(())
            }
            Err(error) => Err(io_error(error)),
        }
    }
}

#[cfg(target_os = "linux")]
impl Drop for TemporaryFile<'_> {
    fn drop(&mut self) {
        if !self.committed
            && let Err(error) = self.remove()
        {
            eprintln!("CLEANUP_FAILED while removing a workspace temporary file: {error}");
        }
    }
}

#[cfg(target_os = "linux")]
fn resolution_error(error: Errno) -> PathError {
    match error {
        Errno::LOOP | Errno::XDEV | Errno::AGAIN => PathError::RestrictedResolution,
        Errno::NOSYS => PathError::ResolutionUnavailable,
        other => io_error(other),
    }
}

#[cfg(target_os = "linux")]
fn io_error(error: Errno) -> PathError {
    PathError::Io(std::io::Error::from(error).kind())
}
