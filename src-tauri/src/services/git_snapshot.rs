//! Private, bounded copy of the files-format Git database used for comparison.
use super::git::{GitError, GitErrorCode};
use rustix::{
    fs::{
        AtFlags, CWD, Dir, FlockOperation, Mode, OFlags, ResolveFlags, flock, fstatvfs, mkdirat,
        openat, openat2, unlinkat,
    },
    io::Errno,
    path::DecInt,
    process::getuid,
};
use sha2::{Digest as _, Sha256};
use std::{
    collections::HashMap,
    ffi::OsStr,
    fs::{File, Metadata},
    io::{Read, Write},
    os::unix::{ffi::OsStrExt, fs::MetadataExt},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

const MAX_BYTES: u64 = 32 * 1024 * 1024;
const MAX_ENTRIES: usize = 4096;
const MAX_INDEX: u64 = 4 * 1024 * 1024;
const MAX_CONFIG: u64 = 64 * 1024;
const MAX_REF: u64 = 4096;
const MAX_PACKED_REFS: u64 = 2 * 1024 * 1024;
const MAX_DEPTH: usize = 12;
const MAX_PATH: usize = 1024;
const MAX_SNAPSHOTS: usize = 4;
const MAX_SCRATCH_ENTRIES: usize = 32;
const COPY_TIME: Duration = Duration::from_secs(10);
const VERIFY_TIME: Duration = Duration::from_secs(5);
const SNAPSHOT_PREFIX: &str = "snapshot-";
const PRIVATE_DIR: Mode = Mode::RWXU;
const PRIVATE_FILE: Mode = Mode::RUSR.union(Mode::WUSR);
const SAFE: ResolveFlags = ResolveFlags::BENEATH
    .union(ResolveFlags::NO_SYMLINKS)
    .union(ResolveFlags::NO_XDEV);

pub(super) struct GitSnapshot {
    temp: TempSnapshot,
    git_dir: PathBuf,
    git_revision: Revision,
    manifest: Vec<Entry>,
    oid_len: usize,
    has_index: bool,
    head_unborn: bool,
    intent_to_add: Vec<Vec<u8>>,
    selection_revision: SelectionSnapshotRevision,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SelectionSnapshotRevision {
    pub git_directory: (u64, u64),
    pub head_reference_digest: [u8; 32],
    pub index_digest: Option<[u8; 32]>,
}

struct RepositoryCapture {
    has_index: bool,
    head_unborn: bool,
    intent_to_add: Vec<Vec<u8>>,
    head_reference_digest: [u8; 32],
    index_digest: Option<[u8; 32]>,
}

impl GitSnapshot {
    pub(super) fn create(
        root: &File,
        scratch: &Path,
        cancel: &AtomicBool,
        deadline: Instant,
    ) -> Result<Self, GitError> {
        let budget = Budget {
            cancel,
            deadline: deadline.min(Instant::now() + COPY_TIME),
        };
        budget.check()?;
        let git = open_git(root)?;
        let git_revision = revision(&git)?;
        let temp = TempSnapshot::create(scratch, root, &budget)?;
        let git_dir = scratch.join(&temp.name).join(".git");
        let result = (|| {
            let destination = create_directory(&temp.directory, ".git")?;
            let mut copy = RepositoryCopy {
                manifest: Vec::new(),
                bytes: 0,
                oid_len: 0,
                budget,
            };
            let captured = copy.repository(&git, &destination)?;
            verify(root, git_revision, &copy.manifest, &copy.budget)?;
            Ok((copy.manifest, copy.oid_len, captured))
        })();
        match result {
            Ok((manifest, oid_len, captured)) => Ok(Self {
                temp,
                git_dir,
                git_revision,
                manifest,
                oid_len,
                has_index: captured.has_index,
                head_unborn: captured.head_unborn,
                intent_to_add: captured.intent_to_add,
                selection_revision: SelectionSnapshotRevision {
                    git_directory: (git_revision.device, git_revision.inode),
                    head_reference_digest: captured.head_reference_digest,
                    index_digest: captured.index_digest,
                },
            }),
            Err(error) => {
                temp.close()?;
                Err(error)
            }
        }
    }

    pub(super) fn git_dir(&self) -> &Path {
        &self.git_dir
    }

    pub(super) fn oid_len(&self) -> usize {
        self.oid_len
    }

    pub(super) fn has_index(&self) -> bool {
        self.has_index
    }

    pub(super) fn selection_revision(&self) -> SelectionSnapshotRevision {
        self.selection_revision
    }

    pub(super) fn head_unborn(&self) -> bool {
        self.head_unborn
    }

    pub(super) fn read_shallow(&self) -> Result<Vec<u8>, GitError> {
        let node = match open_node(&self.temp.directory, Path::new(".git/shallow")) {
            Ok(node) => node,
            Err(Errno::NOENT) => return Ok(Vec::new()),
            Err(error) => return Err(source_resolution(error)),
        };
        if !node.metadata().map_err(|_| source_error())?.is_file() {
            return Err(source_error());
        }
        let file = reopen(&node, OFlags::RDONLY | OFlags::NONBLOCK).map_err(source_resolution)?;
        let mut bytes = Vec::new();
        file.take(MAX_PACKED_REFS + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| source_error())?;
        if bytes.len() as u64 > MAX_PACKED_REFS {
            return Err(GitError::new(GitErrorCode::LimitExceeded));
        }
        Ok(bytes)
    }

    pub(super) fn check_index_path(&self, path: &str) -> Result<(), GitError> {
        if self
            .intent_to_add
            .iter()
            .any(|name| name == path.as_bytes())
        {
            return Err(unsupported("Entrada do índice marcada como intent-to-add."));
        }
        Ok(())
    }

    pub(super) fn verify(
        &self,
        root: &File,
        cancel: &AtomicBool,
        deadline: Instant,
    ) -> Result<(), GitError> {
        let budget = Budget {
            cancel,
            deadline: deadline.min(Instant::now() + VERIFY_TIME),
        };
        verify(root, self.git_revision, &self.manifest, &budget)?;
        let selection = self.selection_revision();
        if self.private_digest(".git/HEAD", MAX_REF, &budget)?
            != Some(selection.head_reference_digest)
            || self.private_digest(".git/index", MAX_INDEX, &budget)? != selection.index_digest
        {
            return Err(stale());
        }
        budget.check()?;
        let git = open_git(root).map_err(|_| stale())?;
        let current = revision(&git).map_err(|_| stale())?;
        if (current.device, current.inode) != selection.git_directory
            || current != self.git_revision
        {
            return Err(stale());
        }
        Ok(())
    }

    fn private_digest(
        &self,
        name: &str,
        max: u64,
        budget: &Budget<'_>,
    ) -> Result<Option<[u8; 32]>, GitError> {
        budget.check()?;
        let node = match open_node(&self.temp.directory, Path::new(name)) {
            Ok(node) => node,
            Err(Errno::NOENT) => return Ok(None),
            Err(_) => return Err(stale()),
        };
        let metadata = node.metadata().map_err(|_| stale())?;
        if !metadata.is_file() || metadata.len() > max {
            return Err(stale());
        }
        let before = Revision::from(metadata);
        let mut file = reopen(&node, OFlags::RDONLY | OFlags::NONBLOCK).map_err(|_| stale())?;
        let mut digest = Sha256::new();
        let mut buffer = [0u8; 32 * 1024];
        let mut count = 0u64;
        loop {
            budget.check()?;
            let size = file.read(&mut buffer).map_err(|_| stale())?;
            if size == 0 {
                break;
            }
            count += size as u64;
            if count > max {
                return Err(stale());
            }
            digest.update(&buffer[..size]);
        }
        if count != before.bytes
            || revision(&file).map_err(|_| stale())? != before
            || revision(&open_node(&self.temp.directory, Path::new(name)).map_err(|_| stale())?)
                .map_err(|_| stale())?
                != before
        {
            return Err(stale());
        }
        Ok(Some(digest.finalize().into()))
    }

    pub(super) fn close(self) -> Result<(), GitError> {
        self.temp.close()
    }
}

struct Budget<'a> {
    cancel: &'a AtomicBool,
    deadline: Instant,
}

impl Budget<'_> {
    fn check(&self) -> Result<(), GitError> {
        if self.cancel.load(Ordering::Acquire) {
            Err(GitError::new(GitErrorCode::Cancelled))
        } else if Instant::now() >= self.deadline {
            Err(error(
                GitErrorCode::Timeout,
                "Prazo de leitura ou verificação da cópia Git excedido.",
            ))
        } else {
            Ok(())
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Revision {
    device: u64,
    inode: u64,
    mode: u32,
    bytes: u64,
    modified: (i64, i64),
    changed: (i64, i64),
}

impl From<Metadata> for Revision {
    fn from(metadata: Metadata) -> Self {
        Self {
            device: metadata.dev(),
            inode: metadata.ino(),
            mode: metadata.mode(),
            bytes: metadata.len(),
            modified: (metadata.mtime(), metadata.mtime_nsec()),
            changed: (metadata.ctime(), metadata.ctime_nsec()),
        }
    }
}

struct Entry {
    path: PathBuf,
    revision: Revision,
}

fn revision(file: &File) -> Result<Revision, GitError> {
    file.metadata()
        .map(Revision::from)
        .map_err(|_| source_error())
}

fn verify(
    root: &File,
    original: Revision,
    entries: &[Entry],
    budget: &Budget<'_>,
) -> Result<(), GitError> {
    budget.check()?;
    let git = open_git(root).map_err(|_| stale())?;
    if revision(&git).map_err(|_| stale())? != original {
        return Err(stale());
    }
    for entry in entries {
        budget.check()?;
        let file = open_node(&git, &entry.path).map_err(|_| stale())?;
        if revision(&file).map_err(|_| stale())? != entry.revision {
            return Err(stale());
        }
    }
    // A concurrent rename during verification must not go unnoticed merely because
    // the metadata above was read using the still-valid descriptor of the old root.
    if revision(&open_git(root).map_err(|_| stale())?).map_err(|_| stale())? != original {
        return Err(stale());
    }
    Ok(())
}

fn open_git(root: &File) -> Result<File, GitError> {
    let git = open_node(root, Path::new(".git")).map_err(|e| match e {
        Errno::NOENT => GitError::new(GitErrorCode::NotRepository),
        _ => source_resolution(e),
    })?;
    let metadata = git.metadata().map_err(|_| source_error())?;
    if !metadata.is_dir() {
        return Err(unsupported(
            "A comparação exige um diretório .git próprio, sem worktree vinculada.",
        ));
    }
    Ok(git)
}

fn open_node(parent: &File, path: &Path) -> rustix::io::Result<File> {
    openat2(
        parent,
        path,
        OFlags::PATH | OFlags::CLOEXEC,
        Mode::empty(),
        SAFE,
    )
    .map(File::from)
}

// Use the same verified procfs reopening pattern as WorkspaceRoot. O_PATH
// allows inspecting the inode without opening a FIFO, device or socket for I/O.
fn reopen(node: &File, options: OFlags) -> rustix::io::Result<File> {
    openat(
        rustix_linux_procfs::proc_self_fd()?,
        DecInt::from_fd(node),
        options | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map(File::from)
}

struct RepositoryCopy<'a> {
    manifest: Vec<Entry>,
    bytes: u64,
    oid_len: usize,
    budget: Budget<'a>,
}

impl RepositoryCopy<'_> {
    fn repository(
        &mut self,
        git: &File,
        destination: &File,
    ) -> Result<RepositoryCapture, GitError> {
        for name in ["commondir", "gitdir", "reftable"] {
            match open_node(git, Path::new(name)) {
                Err(Errno::NOENT) => (),
                Ok(_) => {
                    return Err(unsupported(
                        "Metadados de worktree vinculada ou backend reftable não são aceitos.",
                    ));
                }
                Err(error) => return Err(source_resolution(error)),
            }
        }
        let config = self
            .small_file(git, "config", MAX_CONFIG)?
            .ok_or_else(|| GitError::new(GitErrorCode::NotRepository))?;
        self.oid_len = read_format(&config)?;
        let settings: &[u8] = if self.oid_len == 64 {
            b"[core]\n\trepositoryformatversion = 1\n\tbare = true\n[extensions]\n\tobjectformat = sha256\n"
        } else {
            b"[core]\n\trepositoryformatversion = 0\n\tbare = true\n"
        };
        write_private(destination, "config", settings)?;

        let head = self
            .small_file(git, "HEAD", MAX_REF)?
            .ok_or_else(|| unsupported("HEAD ausente."))?;
        validate_pointer(&head, self.oid_len)?;
        let head_reference_digest = Sha256::digest(&head).into();
        write_private(destination, "HEAD", &head)?;

        let packed = self.small_file(git, "packed-refs", MAX_PACKED_REFS)?;
        if let Some(packed) = &packed {
            self.packed_refs(destination, packed)?;
        }
        if let Some(shallow) = self.small_file(git, "shallow", MAX_PACKED_REFS)? {
            if lines(&shallow).any(|oid| !hex(oid, self.oid_len)) {
                return Err(unsupported("Metadado shallow inválido."));
            }
            write_private(destination, "shallow", &shallow)?;
        }
        let index = self.small_file(git, "index", MAX_INDEX)?;
        let index_digest = index.as_deref().map(|bytes| Sha256::digest(bytes).into());
        let intent_to_add = if let Some(bytes) = &index {
            let result = inspect_index(bytes, self.oid_len / 2, &self.budget)?;
            write_private(destination, "index", bytes)?;
            result
        } else {
            Vec::new()
        };

        for (name, kind) in [("refs", Tree::Refs), ("objects", Tree::Objects)] {
            let target = create_directory(destination, name)?;
            let path = Path::new(name);
            let node = match open_node(git, path) {
                Ok(node) => node,
                Err(Errno::NOENT) if kind == Tree::Refs => continue,
                Err(err) => return Err(source_resolution(err)),
            };
            self.track(path, &node)?;
            self.tree(&node, Some(&target), path, kind, 1)?;
        }
        let head_unborn =
            self.head_unborn(destination, head, packed.as_deref().unwrap_or_default())?;
        Ok(RepositoryCapture {
            has_index: index.is_some(),
            head_unborn,
            intent_to_add,
            head_reference_digest,
            index_digest,
        })
    }

    fn head_unborn(
        &self,
        destination: &File,
        mut pointer: Vec<u8>,
        packed: &[u8],
    ) -> Result<bool, GitError> {
        for _ in 0..5 {
            self.budget.check()?;
            let value = pointer.strip_suffix(b"\n").unwrap_or(&pointer);
            let Some(name) = value.strip_prefix(b"ref: ") else {
                return Ok(false);
            };
            let path = Path::new(OsStr::from_bytes(name));
            let node = match open_node(destination, path) {
                Ok(node) => node,
                Err(Errno::NOENT) => {
                    for line in lines(packed) {
                        self.budget.check()?;
                        if split_byte(line, b' ').is_some_and(|(oid, packed_ref)| {
                            hex(oid, self.oid_len) && name == packed_ref
                        }) {
                            return Ok(false);
                        }
                    }
                    return Ok(true);
                }
                Err(_) => return Err(destination_error()),
            };
            if !node.metadata().map_err(|_| destination_error())?.is_file() {
                return Err(unsupported(
                    "Referência simbólica Git não aponta para arquivo regular.",
                ));
            }
            let mut content = Vec::new();
            reopen(&node, OFlags::RDONLY | OFlags::NONBLOCK)
                .map_err(|_| destination_error())?
                .take(MAX_REF + 1)
                .read_to_end(&mut content)
                .map_err(|_| destination_error())?;
            if content.len() as u64 > MAX_REF {
                return Err(limit("Limite de bytes da referência Git excedido."));
            }
            validate_pointer(&content, self.oid_len)?;
            pointer = content;
        }
        Err(unsupported(
            "Cadeia de referências simbólicas Git excede o limite.",
        ))
    }

    fn track(&mut self, path: &Path, node: &File) -> Result<Revision, GitError> {
        self.budget.check()?;
        if self.manifest.len() >= MAX_ENTRIES || path.as_os_str().as_bytes().len() > MAX_PATH {
            return Err(limit(
                "Limite de arquivos ou caminhos da cópia Git excedido.",
            ));
        }
        let revision = revision(node)?;
        self.manifest.push(Entry {
            path: path.to_path_buf(),
            revision,
        });
        Ok(revision)
    }

    fn small_file(
        &mut self,
        parent: &File,
        name: &str,
        cap: u64,
    ) -> Result<Option<Vec<u8>>, GitError> {
        let path = Path::new(name);
        let node = match open_node(parent, path) {
            Ok(node) => node,
            Err(Errno::NOENT) => return Ok(None),
            Err(err) => return Err(source_resolution(err)),
        };
        let mut bytes = Vec::new();
        self.copy_file(path, &node, cap, &mut bytes)?;
        Ok(Some(bytes))
    }

    fn copy_file(
        &mut self,
        path: &Path,
        node: &File,
        cap: u64,
        to: &mut impl Write,
    ) -> Result<(), GitError> {
        let initial = self.track(path, node)?;
        if !node.metadata().map_err(|_| source_error())?.is_file() {
            return Err(unsupported("A cópia Git exige arquivos regulares."));
        }
        if initial.bytes > cap || self.bytes + initial.bytes > MAX_BYTES {
            return Err(limit("Limite de bytes da cópia Git excedido."));
        }
        let mut input =
            reopen(node, OFlags::RDONLY | OFlags::NONBLOCK).map_err(source_resolution)?;
        let mut buffer = [0; 32 * 1024];
        let mut copied = 0;
        loop {
            self.budget.check()?;
            let size = input.read(&mut buffer).map_err(|_| source_error())?;
            if size == 0 {
                break;
            }
            copied += size as u64;
            if copied > initial.bytes {
                return Err(stale());
            }
            to.write_all(&buffer[..size]).map_err(destination_io)?;
        }
        if copied != initial.bytes || revision(&input)? != initial {
            return Err(stale());
        }
        self.bytes += copied;
        Ok(())
    }

    fn packed_refs(&self, destination: &File, contents: &[u8]) -> Result<(), GitError> {
        let mut output = create_file(destination, "packed-refs")?;
        let mut previous = None;
        for line in lines(contents) {
            self.budget.check()?;
            if line.starts_with(b"#") {
                continue;
            }
            let include = if let Some(oid) = line.strip_prefix(b"^") {
                if !hex(oid, self.oid_len) {
                    return Err(unsupported("Entrada peeled inválida em packed-refs."));
                }
                previous
                    .take()
                    .ok_or_else(|| unsupported("Entrada peeled sem referência em packed-refs."))?
            } else {
                let (oid, name) = split_byte(line, b' ')
                    .ok_or_else(|| unsupported("Entrada inválida em packed-refs."))?;
                if !hex(oid, self.oid_len) || !valid_ref(name) {
                    return Err(unsupported("Entrada inválida em packed-refs."));
                }
                let include = !is_replace(name);
                previous = Some(include);
                include
            };
            if include {
                output
                    .write_all(line)
                    .and_then(|()| output.write_all(b"\n"))
                    .map_err(destination_io)?;
            }
        }
        Ok(())
    }

    fn tree(
        &mut self,
        source: &File,
        destination: Option<&File>,
        path: &Path,
        tree: Tree,
        depth: usize,
    ) -> Result<(), GitError> {
        if depth > MAX_DEPTH {
            return Err(limit("Profundidade dos metadados Git excedida."));
        }
        let input =
            reopen(source, OFlags::RDONLY | OFlags::DIRECTORY).map_err(source_resolution)?;
        let mut packs = HashMap::<Vec<u8>, u8>::new();
        for entry in Dir::new(input).map_err(source_resolution)? {
            self.budget.check()?;
            let entry = entry.map_err(source_resolution)?;
            let name = entry.file_name().to_bytes();
            if matches!(name, b"." | b"..") {
                continue;
            }
            let basename = OsStr::from_bytes(name);
            let relative = path.join(basename);
            let node = open_node(source, Path::new(basename)).map_err(source_resolution)?;
            let metadata = node.metadata().map_err(|_| source_error())?;
            if !metadata.is_file() && !metadata.is_dir() {
                return Err(unsupported("Entrada especial nos metadados Git."));
            }
            let action =
                tree.action(name, metadata.is_dir(), self.oid_len, &relative, &mut packs)?;
            match action {
                Action::Visit(child, retain) => {
                    self.track(&relative, &node)?;
                    let output = destination
                        .filter(|_| retain)
                        .map(|dir| create_directory(dir, basename))
                        .transpose()?;
                    self.tree(&node, output.as_ref(), &relative, child, depth + 1)?;
                }
                Action::Object => {
                    let destination = destination.ok_or_else(source_error)?;
                    let mut output = create_file(destination, basename)?;
                    self.copy_file(&relative, &node, MAX_BYTES, &mut output)?;
                }
                Action::Ref => {
                    let mut content = Vec::new();
                    self.copy_file(&relative, &node, MAX_REF, &mut content)?;
                    validate_pointer(&content, self.oid_len)?;
                    write_private(destination.ok_or_else(source_error)?, basename, &content)?;
                }
                Action::Ignore => {
                    self.track(&relative, &node)?;
                }
            }
        }
        if packs.values().any(|flags| *flags != 3) {
            return Err(unsupported("Pacote Git sem par .pack e .idx."));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tree {
    Refs,
    Objects,
    Loose,
    Pack,
    ObjectInfo,
    Ignore,
}

enum Action {
    Visit(Tree, bool),
    Object,
    Ref,
    Ignore,
}

impl Tree {
    fn action(
        self,
        name: &[u8],
        directory: bool,
        oid_len: usize,
        path: &Path,
        packs: &mut HashMap<Vec<u8>, u8>,
    ) -> Result<Action, GitError> {
        let ignore = if directory {
            Action::Visit(Self::Ignore, false)
        } else {
            Action::Ignore
        };
        let action = match self {
            Self::Refs if is_replace(path.as_os_str().as_bytes()) => ignore,
            Self::Refs if !directory && name.ends_with(b".lock") => Action::Ignore,
            Self::Refs if valid_ref(path.as_os_str().as_bytes()) => {
                if directory {
                    Action::Visit(Self::Refs, true)
                } else {
                    Action::Ref
                }
            }
            Self::Objects if directory && hex(name, 2) => Action::Visit(Self::Loose, true),
            Self::Objects if directory && name == b"info" => Action::Visit(Self::ObjectInfo, false),
            Self::Objects if directory && name == b"pack" => Action::Visit(Self::Pack, true),
            Self::Loose if !directory && hex(name, oid_len - 2) => Action::Object,
            Self::Pack if !directory => return pack_action(name, oid_len, packs),
            Self::Pack if name == b"multi-pack-index.d" => ignore,
            Self::ObjectInfo if matches!(name, b"alternates" | b"http-alternates") => {
                return Err(unsupported(
                    "Alternates do banco de objetos Git não são aceitos.",
                ));
            }
            Self::ObjectInfo | Self::Ignore => ignore,
            _ => {
                return Err(unsupported(
                    "Estrutura de objetos ou referências Git não suportada.",
                ));
            }
        };
        Ok(action)
    }
}

fn pack_action(
    name: &[u8],
    oid_len: usize,
    packs: &mut HashMap<Vec<u8>, u8>,
) -> Result<Action, GitError> {
    if name == b"multi-pack-index" || name.starts_with(b"multi-pack-index-") {
        return Ok(Action::Ignore);
    }
    let (oid, suffix) = name
        .strip_prefix(b"pack-")
        .and_then(|name| split_byte(name, b'.'))
        .ok_or_else(|| unsupported("Nome de pacote Git não suportado."))?;
    if !hex(oid, oid_len) {
        return Err(unsupported("Identidade de pacote Git inválida."));
    }
    let flag = match suffix {
        b"pack" => 1,
        b"idx" => 2,
        b"rev" | b"bitmap" | b"mtimes" | b"keep" => return Ok(Action::Ignore),
        b"promisor" => return Err(unsupported("Pacotes de clone parcial não são aceitos.")),
        _ => return Err(unsupported("Extensão de pacote Git não suportada.")),
    };
    if !packs.contains_key(oid) && packs.len() >= MAX_ENTRIES {
        return Err(limit("Limite de pacotes Git excedido."));
    }
    *packs.entry(oid.to_owned()).or_default() |= flag;
    Ok(Action::Object)
}

fn is_replace(name: &[u8]) -> bool {
    name == b"refs/replace" || name.starts_with(b"refs/replace/")
}

fn valid_ref(name: &[u8]) -> bool {
    name.strip_prefix(b"refs/").is_some_and(|rest| {
        rest != b"@"
            && !rest.ends_with(b".")
            && !rest.windows(2).any(|part| matches!(part, b".." | b"@{"))
            && !rest.iter().any(|byte| {
                *byte <= b' '
                    || matches!(byte, 0x7f | b'~' | b'^' | b':' | b'?' | b'*' | b'[' | b'\\')
            })
            && rest.split(|byte| *byte == b'/').all(|part| {
                !part.is_empty() && !part.starts_with(b".") && !part.ends_with(b".lock")
            })
    })
}

fn validate_pointer(bytes: &[u8], oid_len: usize) -> Result<(), GitError> {
    let bytes = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    if hex(bytes, oid_len)
        || bytes
            .strip_prefix(b"ref: ")
            .is_some_and(|name| valid_ref(name) && !is_replace(name))
    {
        Ok(())
    } else {
        Err(unsupported("Referência Git inválida ou não suportada."))
    }
}

fn hex(bytes: &[u8], len: usize) -> bool {
    bytes.len() == len
        && bytes
            .iter()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}

fn split_byte(contents: &[u8], byte: u8) -> Option<(&[u8], &[u8])> {
    let position = contents.iter().position(|candidate| *candidate == byte)?;
    Some((&contents[..position], &contents[position + 1..]))
}

fn lines(contents: &[u8]) -> impl Iterator<Item = &[u8]> {
    contents
        .strip_suffix(b"\n")
        .unwrap_or(contents)
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
}

// Inspect only the format fields in the primary config. A conservative grammar
// rejects multiline/ambiguous declarations instead of expanding config includes.
fn read_format(contents: &[u8]) -> Result<usize, GitError> {
    let contents = contents.strip_prefix(b"\xef\xbb\xbf").unwrap_or(contents);
    let contents = std::str::from_utf8(contents).map_err(|_| config_error())?;
    if contents.contains('\0') {
        return Err(config_error());
    }
    let mut section = "";
    let mut version = None;
    let mut algorithm = None;
    let mut storage = None;
    for line in contents.lines() {
        let line = line.trim_ascii();
        if line.is_empty() || line.starts_with(['#', ';']) {
            continue;
        }
        if line.ends_with('\\') {
            return Err(config_error());
        }
        if let Some(header) = line.strip_prefix('[') {
            let name = header
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
                .next()
                .ok_or_else(config_error)?;
            let suffix = &header[name.len()..];
            if name.is_empty() || !suffix.contains(']') {
                return Err(config_error());
            }
            let simple = suffix.strip_prefix(']').is_some_and(|end| {
                let end = end.trim_ascii_start();
                end.is_empty() || end.starts_with(['#', ';'])
            });
            section = if name.eq_ignore_ascii_case("core") {
                if !simple {
                    return Err(config_error());
                }
                "core"
            } else if name.eq_ignore_ascii_case("extensions") {
                if !simple {
                    return Err(config_error());
                }
                "extensions"
            } else {
                ""
            };
            continue;
        }
        let key = line
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
            .next()
            .ok_or_else(config_error)?;
        if key.is_empty() {
            return Err(config_error());
        }
        if section == "core" && key.eq_ignore_ascii_case("worktree") {
            return Err(unsupported(
                "Configuração core.worktree não suportada na comparação.",
            ));
        }
        let field = if section == "core" && key.eq_ignore_ascii_case("repositoryformatversion") {
            &mut version
        } else if section == "extensions" && key.eq_ignore_ascii_case("objectformat") {
            &mut algorithm
        } else if section == "extensions" && key.eq_ignore_ascii_case("refstorage") {
            &mut storage
        } else if section == "extensions" {
            return Err(unsupported(
                "Extensão do formato de repositório Git não suportada.",
            ));
        } else {
            continue;
        };
        let value = line[key.len()..]
            .trim_ascii_start()
            .strip_prefix('=')
            .ok_or_else(config_error)?;
        let value = value
            .split(['#', ';'])
            .next()
            .ok_or_else(config_error)?
            .trim_ascii();
        let value = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or(value);
        if field.replace(value).is_some() {
            return Err(config_error());
        }
    }
    if !matches!(storage, None | Some("files")) || version == Some("0") && storage.is_some() {
        return Err(unsupported("Backend de referências Git não suportado."));
    }
    match (version, algorithm, storage) {
        (None | Some("0"), None, None) | (Some("1"), None | Some("sha1"), _) => Ok(40),
        (Some("1"), Some("sha256"), _) => Ok(64),
        _ => Err(config_error()),
    }
}

fn config_error() -> GitError {
    unsupported("Configuração de formato do repositório Git inválida ou não suportada.")
}

fn inspect_index(
    bytes: &[u8],
    oid_bytes: usize,
    budget: &Budget<'_>,
) -> Result<Vec<Vec<u8>>, GitError> {
    let body = bytes
        .get(..bytes.len().checked_sub(oid_bytes).ok_or_else(index_error)?)
        .ok_or_else(index_error)?;
    let checksum = bytes.get(body.len()..).ok_or_else(index_error)?;
    let checksum_matches = match oid_bytes {
        20 => {
            let actual = sha1_checked::Sha1::try_digest(body);
            !actual.has_collision() && actual.hash()[..] == checksum[..]
        }
        32 => Sha256::digest(body).as_slice() == checksum,
        _ => false,
    };
    if !checksum_matches {
        return Err(index_error());
    }
    if !body.starts_with(b"DIRC") {
        return Err(index_error());
    }
    let version = read_u32(body, 4)?;
    if !matches!(version, 2 | 3) {
        return Err(unsupported(
            "A comparação aceita apenas índices Git nas versões 2 e 3.",
        ));
    }
    let entries = read_u32(body, 8)?;
    let mut offset = 12;
    let mut intent_to_add = Vec::new();
    for _ in 0..entries {
        budget.check()?;
        let start = offset;
        offset += 40 + oid_bytes;
        let flags = read_u16(body, offset)?;
        offset += 2;
        let extended = if flags & 0x4000 != 0 {
            let extended = read_u16(body, offset)?;
            if version == 2 || extended & !0x6000 != 0 {
                return Err(index_error());
            }
            offset += 2;
            extended
        } else {
            0
        };
        let rest = body.get(offset..).ok_or_else(index_error)?;
        let path_len = rest
            .iter()
            .position(|byte| *byte == 0)
            .ok_or_else(index_error)?;
        let path = &rest[..path_len];
        // Split-index entries can omit names. Defer that decision until the
        // mandatory extension section has been checked for the `link` record.
        if usize::from(flags & 0x0fff) != path_len.min(0x0fff) {
            return Err(index_error());
        }
        if extended & 0x2000 != 0 {
            intent_to_add.push(path.to_vec());
        }
        let padded = (offset + path_len + 1 - start).next_multiple_of(8);
        let next = start + padded;
        if body
            .get(offset + path_len..next)
            .ok_or_else(index_error)?
            .iter()
            .any(|b| *b != 0)
        {
            return Err(index_error());
        }
        offset = next;
    }
    while offset < body.len() {
        budget.check()?;
        let name = body.get(offset..offset + 4).ok_or_else(index_error)?;
        let length = read_u32(body, offset + 4)? as usize;
        if name == b"link" {
            return Err(unsupported(
                "Split index do Git não é aceito na comparação.",
            ));
        }
        if !matches!(
            name,
            b"TREE" | b"REUC" | b"UNTR" | b"FSMN" | b"EOIE" | b"IEOT"
        ) {
            return Err(unsupported("Extensão do índice Git não suportada."));
        }
        offset = offset
            .checked_add(8 + length)
            .filter(|offset| *offset <= body.len())
            .ok_or_else(index_error)?;
    }
    Ok(intent_to_add)
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, GitError> {
    let word = bytes.get(offset..offset + 2).ok_or_else(index_error)?;
    Ok(u16::from_be_bytes([word[0], word[1]]))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, GitError> {
    let word = bytes.get(offset..offset + 4).ok_or_else(index_error)?;
    Ok(u32::from_be_bytes([word[0], word[1], word[2], word[3]]))
}

fn index_error() -> GitError {
    unsupported("Estrutura do índice Git inválida ou incompatível.")
}

struct TempSnapshot {
    parent: File,
    directory: File,
    name: String,
    removed: bool,
}

impl TempSnapshot {
    fn create(scratch: &Path, workspace: &File, budget: &Budget<'_>) -> Result<Self, GitError> {
        if !scratch.is_absolute()
            || scratch
                .components()
                .any(|part| matches!(part, Component::ParentDir | Component::CurDir))
        {
            return Err(destination_error());
        }
        let parent_path = scratch.parent().ok_or_else(destination_error)?;
        let name = scratch.file_name().ok_or_else(destination_error)?;
        let parent = openat2(
            CWD,
            parent_path,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
            ResolveFlags::NO_SYMLINKS,
        )
        .map(File::from)
        .map_err(|_| destination_error())?;
        outside_workspace(&parent, workspace, budget)?;
        match mkdirat(&parent, name, PRIVATE_DIR) {
            Ok(()) | Err(Errno::EXIST) => (),
            Err(e) => return Err(destination_io(e.into())),
        }
        let parent = private_directory(&parent, name).map_err(|_| destination_error())?;
        let registry =
            reopen(&parent, OFlags::RDONLY | OFlags::DIRECTORY).map_err(|_| destination_error())?;
        loop {
            budget.check()?;
            match flock(&registry, FlockOperation::NonBlockingLockExclusive) {
                Ok(()) => break,
                Err(Errno::WOULDBLOCK) => thread::sleep(Duration::from_millis(10)),
                Err(_) => return Err(destination_error()),
            }
        }
        if reap_snapshots(&parent, budget)? >= MAX_SNAPSHOTS {
            return Err(limit("Limite de cópias Git simultâneas atingido."));
        }
        let space = fstatvfs(&parent).map_err(|_| destination_error())?;
        let reserved_inodes = MAX_ENTRIES as u64 + 8;
        let available = space.f_bavail.saturating_mul(space.f_frsize);
        let required = MAX_BYTES.saturating_add(reserved_inodes.saturating_mul(space.f_frsize));
        if available < required || space.f_files != 0 && space.f_favail < reserved_inodes {
            return Err(limit(
                "Espaço temporário disponível insuficiente para o limite da cópia Git.",
            ));
        }
        let name = format!("{SNAPSHOT_PREFIX}{}", uuid::Uuid::new_v4().simple());
        mkdirat(&parent, &name, PRIVATE_DIR).map_err(|e| destination_io(e.into()))?;
        let directory = match private_directory(&parent, OsStr::new(&name)) {
            Ok(directory) => directory,
            Err(_) => {
                unlinkat(&parent, &name, AtFlags::REMOVEDIR).map_err(|_| cleanup_error())?;
                return Err(destination_error());
            }
        };
        let temp = Self {
            parent,
            directory,
            name,
            removed: false,
        };
        if flock(&temp.directory, FlockOperation::NonBlockingLockExclusive).is_err() {
            temp.close()?;
            return Err(destination_error());
        }
        // The registry lock spans mkdir and the child lock acquisition. Process
        // death releases both; another session may then safely reap the child.
        drop(registry);
        Ok(temp)
    }

    fn close(mut self) -> Result<(), GitError> {
        self.remove()
    }

    fn remove(&mut self) -> Result<(), GitError> {
        if !self.removed {
            remove_snapshot(&self.parent, &self.directory, OsStr::new(&self.name))?;
            self.removed = true;
        }
        Ok(())
    }
}

impl Drop for TempSnapshot {
    fn drop(&mut self) {
        if self.remove().is_err() {
            eprintln!("CLEANUP_FAILED while removing the private Git comparison snapshot");
        }
    }
}

fn outside_workspace(parent: &File, workspace: &File, budget: &Budget<'_>) -> Result<(), GitError> {
    let workspace = revision(workspace)?;
    let mut current = parent.try_clone().map_err(|_| destination_error())?;
    loop {
        budget.check()?;
        let metadata = current.metadata().map_err(|_| destination_error())?;
        if (metadata.dev(), metadata.ino()) == (workspace.device, workspace.inode) {
            return Err(unsupported(
                "O diretório temporário Git deve ficar fora do workspace.",
            ));
        }
        let next = openat(
            &current,
            "..",
            OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map(File::from)
        .map_err(|_| destination_error())?;
        let next_stat = next.metadata().map_err(|_| destination_error())?;
        if (metadata.dev(), metadata.ino()) == (next_stat.dev(), next_stat.ino()) {
            return Ok(());
        }
        current = next;
    }
}

fn private_directory(parent: &File, name: &OsStr) -> rustix::io::Result<File> {
    let directory = openat2(
        parent,
        name,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
        SAFE,
    )
    .map(File::from)?;
    let metadata = directory
        .metadata()
        .map_err(|e| Errno::from_io_error(&e).unwrap_or(Errno::IO))?;
    if metadata.uid() != getuid().as_raw() || metadata.mode() & 0o7777 != 0o700 {
        return Err(Errno::PERM);
    }
    Ok(directory)
}

fn reap_snapshots(parent: &File, budget: &Budget<'_>) -> Result<usize, GitError> {
    let mut active = 0;
    for (count, entry) in Dir::read_from(parent)
        .map_err(|_| cleanup_error())?
        .enumerate()
    {
        budget.check()?;
        if count >= MAX_SCRATCH_ENTRIES {
            return Err(limit(
                "Limite de entradas no diretório temporário Git excedido.",
            ));
        }
        let entry = entry.map_err(|_| cleanup_error())?;
        let name = entry.file_name().to_bytes();
        if !name
            .strip_prefix(SNAPSHOT_PREFIX.as_bytes())
            .is_some_and(|suffix| hex(suffix, 32))
        {
            continue;
        }
        let name = OsStr::from_bytes(name);
        let directory = match private_directory(parent, name) {
            Ok(directory) => directory,
            Err(Errno::NOENT) => continue,
            Err(_) => return Err(cleanup_error()),
        };
        match flock(&directory, FlockOperation::NonBlockingLockExclusive) {
            Ok(()) => remove_snapshot(parent, &directory, name)?,
            Err(Errno::WOULDBLOCK) => active += 1,
            Err(_) => return Err(cleanup_error()),
        }
    }
    Ok(active)
}

fn remove_snapshot(parent: &File, directory: &File, name: &OsStr) -> Result<(), GitError> {
    let empty = |error| match error {
        Errno::NOENT => Ok(()),
        _ => Err(cleanup_error()),
    };
    let mut remaining = MAX_ENTRIES + 8;
    clear_directory(directory, 0, &mut remaining)?;
    unlinkat(parent, name, AtFlags::REMOVEDIR).or_else(empty)
}

fn clear_directory(directory: &File, depth: usize, remaining: &mut usize) -> Result<(), GitError> {
    if depth > MAX_DEPTH + 2 {
        return Err(cleanup_error());
    }
    for entry in Dir::read_from(directory).map_err(|_| cleanup_error())? {
        let entry = entry.map_err(|_| cleanup_error())?;
        let bytes = entry.file_name().to_bytes();
        if matches!(bytes, b"." | b"..") {
            continue;
        }
        *remaining = remaining.checked_sub(1).ok_or_else(cleanup_error)?;
        let name = OsStr::from_bytes(bytes);
        let node = open_node(directory, Path::new(name)).map_err(|_| cleanup_error())?;
        let flags = if node.metadata().map_err(|_| cleanup_error())?.is_dir() {
            let child =
                reopen(&node, OFlags::RDONLY | OFlags::DIRECTORY).map_err(|_| cleanup_error())?;
            clear_directory(&child, depth + 1, remaining)?;
            AtFlags::REMOVEDIR
        } else {
            AtFlags::empty()
        };
        unlinkat(directory, name, flags).map_err(|_| cleanup_error())?;
    }
    Ok(())
}

fn create_directory(parent: &File, name: impl rustix::path::Arg + Copy) -> Result<File, GitError> {
    mkdirat(parent, name, PRIVATE_DIR).map_err(|e| destination_io(e.into()))?;
    openat2(
        parent,
        name,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
        SAFE,
    )
    .map(File::from)
    .map_err(|_| destination_error())
}

fn create_file(parent: &File, name: impl rustix::path::Arg) -> Result<File, GitError> {
    openat2(
        parent,
        name,
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC,
        PRIVATE_FILE,
        SAFE,
    )
    .map(File::from)
    .map_err(|e| destination_io(e.into()))
}

fn write_private(
    parent: &File,
    name: impl rustix::path::Arg,
    bytes: &[u8],
) -> Result<(), GitError> {
    create_file(parent, name)?
        .write_all(bytes)
        .map_err(destination_io)
}

fn error(code: GitErrorCode, message: &str) -> GitError {
    let mut error = GitError::new(code);
    error.message = message.to_owned();
    error
}

fn unsupported(message: &str) -> GitError {
    error(GitErrorCode::InvalidInput, message)
}

fn limit(message: &str) -> GitError {
    error(GitErrorCode::LimitExceeded, message)
}

fn stale() -> GitError {
    error(
        GitErrorCode::ToolFailed,
        "O repositório Git mudou durante a comparação. Atualize e tente novamente.",
    )
}

fn source_error() -> GitError {
    error(
        GitErrorCode::ToolFailed,
        "Não foi possível ler os metadados Git com segurança.",
    )
}

fn source_resolution(err: Errno) -> GitError {
    match err {
        Errno::LOOP | Errno::XDEV => {
            unsupported("Symlinks e montagens cruzadas em metadados Git não são aceitos.")
        }
        Errno::NOSYS => {
            let mut error = error(
                GitErrorCode::ToolFailed,
                "A resolução segura openat2 está indisponível.",
            );
            error.retryable = false;
            error
        }
        Errno::AGAIN | Errno::NOENT => stale(),
        _ => source_error(),
    }
}

fn destination_io(error: std::io::Error) -> GitError {
    match Errno::from_io_error(&error) {
        Some(Errno::NOSPC | Errno::DQUOT | Errno::FBIG) => {
            limit("Espaço ou cota da cópia temporária Git excedidos.")
        }
        _ => destination_error(),
    }
}

fn destination_error() -> GitError {
    error(
        GitErrorCode::ToolFailed,
        "Não foi possível preparar a cópia Git em um diretório privado.",
    )
}

fn cleanup_error() -> GitError {
    error(
        GitErrorCode::CleanupFailed,
        "Não foi possível concluir a limpeza da cópia temporária Git.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustix::fs::{CWD, Mode, mkfifoat};
    use std::{fs, os::unix::fs::symlink, process::Command, sync::Arc};

    struct Fixture {
        dir: PathBuf,
        worktree: PathBuf,
        scratch: PathBuf,
        cancel: AtomicBool,
    }

    impl Fixture {
        fn new(format: &str) -> Self {
            let dir = std::env::temp_dir()
                .join(format!("arp-git-snapshot-test-{}", uuid::Uuid::new_v4()));
            let worktree = dir.join("repo");
            let scratch = dir.join("snapshots");
            fs::create_dir_all(&worktree).unwrap();
            let fixture = Self {
                dir,
                worktree,
                scratch,
                cancel: AtomicBool::new(false),
            };
            fixture.git([
                "init",
                "--initial-branch=main",
                "--template=",
                "--object-format",
                format,
            ]);
            fixture
        }

        fn git(&self, args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Vec<u8> {
            run_git(&self.worktree, args)
        }

        fn commit(&self) {
            fs::write(self.worktree.join("fixture.txt"), b"fixture data\n").unwrap();
            self.git(["add", "--", "fixture.txt"]);
            self.git(["commit", "-m", "fixture"]);
        }

        fn root(&self) -> File {
            File::open(&self.worktree).unwrap()
        }

        fn snapshot(&self) -> Result<GitSnapshot, GitError> {
            GitSnapshot::create(
                &self.root(),
                &self.scratch,
                &self.cancel,
                Instant::now() + COPY_TIME,
            )
        }

        fn assert_clean(&self) {
            assert_eq!(fs::read_dir(&self.scratch).unwrap().count(), 0);
        }

        fn assert_rejected(&self, message: &str) {
            match self.snapshot() {
                Ok(_) => panic!("unexpected snapshot"),
                Err(error) => assert!(error.message.contains(message), "{error:?}"),
            }
            self.assert_clean();
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            if let Err(error) = fs::remove_dir_all(&self.dir) {
                panic!("fixture cleanup: {error}");
            }
        }
    }

    fn run_git(cwd: &Path, args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Vec<u8> {
        let output = Command::new("/usr/bin/git")
            .current_dir(cwd)
            .env_clear()
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_AUTHOR_NAME", "ArP fixture")
            .env("GIT_COMMITTER_NAME", "ArP fixture")
            .env("GIT_AUTHOR_EMAIL", "demo@example.invalid")
            .env("GIT_COMMITTER_EMAIL", "demo@example.invalid")
            .env("GIT_AUTHOR_DATE", "2000-01-01T00:00:00+00:00")
            .env("GIT_COMMITTER_DATE", "2000-01-01T00:00:00+00:00")
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git fixture: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        output.stdout
    }

    #[test]
    fn selection_revision_captures_git_identity_head_and_index_and_detects_tampering() {
        for format in ["sha1", "sha256"] {
            let fixture = Fixture::new(format);
            fixture.commit();
            let root = fixture.root();
            let snapshot = fixture.snapshot().unwrap();
            let head = fs::read(fixture.worktree.join(".git/HEAD")).unwrap();
            let index = fs::read(fixture.worktree.join(".git/index")).unwrap();
            let metadata = fs::metadata(fixture.worktree.join(".git")).unwrap();
            let revision = snapshot.selection_revision();
            assert_eq!(revision.git_directory, (metadata.dev(), metadata.ino()));
            assert_eq!(
                revision.head_reference_digest,
                <[u8; 32]>::from(Sha256::digest(&head))
            );
            assert_eq!(
                revision.index_digest,
                Some(<[u8; 32]>::from(Sha256::digest(&index)))
            );
            let deadline = Instant::now() + COPY_TIME;
            fs::write(snapshot.git_dir().join("HEAD"), b"ref: refs/heads/other\n").unwrap();
            assert!(snapshot.verify(&root, &fixture.cancel, deadline).is_err());
            fs::write(snapshot.git_dir().join("HEAD"), &head).unwrap();
            snapshot.verify(&root, &fixture.cancel, deadline).unwrap();
            fs::write(snapshot.git_dir().join("index"), b"modified index").unwrap();
            assert!(snapshot.verify(&root, &fixture.cancel, deadline).is_err());
            snapshot.close().unwrap();
            fixture.assert_clean();
        }
    }

    #[test]
    fn creates_private_copy_of_loose_and_packed_databases() {
        for (format, oid_len) in [("sha1", 40), ("sha256", 64)] {
            let fixture = Fixture::new(format);
            fixture.commit();
            let head = fixture.git(["rev-parse", "HEAD"]);
            let indexed = fixture.git(["ls-files", "--stage", "-z"]);
            for packed in [false, true] {
                if packed {
                    fixture.git(["gc", "--quiet"]);
                }
                let snapshot = fixture.snapshot().unwrap();
                assert_eq!(snapshot.oid_len(), oid_len);
                assert!(snapshot.has_index());
                assert!(!snapshot.head_unborn());
                assert_eq!(snapshot.git_dir().metadata().unwrap().mode() & 0o777, 0o700);
                let original_index = fixture.worktree.join(".git/index");
                let copied_index = snapshot.git_dir().join("index");
                assert_eq!(copied_index.metadata().unwrap().mode() & 0o777, 0o600);
                assert_ne!(
                    original_index.metadata().unwrap().ino(),
                    copied_index.metadata().unwrap().ino()
                );
                assert_eq!(
                    fs::read(original_index).unwrap(),
                    fs::read(copied_index).unwrap()
                );
                assert_eq!(head, run_git(snapshot.git_dir(), ["rev-parse", "HEAD"]));
                assert_eq!(
                    indexed,
                    run_git(snapshot.git_dir(), ["ls-files", "--stage", "-z"])
                );
                assert_eq!(
                    b"fixture data\n",
                    run_git(snapshot.git_dir(), ["cat-file", "blob", "HEAD:fixture.txt"])
                        .as_slice()
                );
                snapshot
                    .verify(
                        &fixture.root(),
                        &fixture.cancel,
                        Instant::now() + VERIFY_TIME,
                    )
                    .unwrap();
                snapshot.close().unwrap();
                fixture.assert_clean();
            }
        }
    }

    #[test]
    fn private_copy_can_fetch_from_a_local_fixture_without_changing_original_refs() {
        for format in ["sha1", "sha256"] {
            let fixture = Fixture::new(format);
            fixture.commit();
            let snapshot = fixture.snapshot().unwrap();

            fs::write(fixture.worktree.join("fixture.txt"), b"new remote data\n").unwrap();
            fixture.git(["commit", "-am", "remote update"]);
            let original_head = fixture.git(["rev-parse", "HEAD"]);
            let original_index = fs::read(fixture.worktree.join(".git/index")).unwrap();
            run_git(
                snapshot.git_dir(),
                [
                    "fetch",
                    "--no-tags",
                    "--no-write-fetch-head",
                    "--no-recurse-submodules",
                    "--",
                    fixture.worktree.to_str().unwrap(),
                    "+refs/heads/main:refs/remotes/fixture/main",
                ],
            );
            assert_eq!(
                run_git(
                    snapshot.git_dir(),
                    ["rev-parse", "refs/remotes/fixture/main"]
                ),
                original_head
            );
            assert_eq!(fixture.git(["rev-parse", "HEAD"]), original_head);
            assert_eq!(
                fs::read(fixture.worktree.join(".git/index")).unwrap(),
                original_index
            );
            assert!(
                !fixture
                    .worktree
                    .join(".git/refs/remotes/fixture/main")
                    .exists()
            );
            assert_eq!(
                fs::read(fixture.worktree.join("fixture.txt")).unwrap(),
                b"new remote data\n"
            );
            snapshot.close().unwrap();
            fixture.assert_clean();
        }
    }

    #[test]
    fn omits_repository_config_includes_hooks_and_replace_refs() {
        let fixture = Fixture::new("sha1");
        let unborn = fixture.snapshot().unwrap();
        assert!(unborn.head_unborn());
        assert!(!unborn.has_index());
        unborn.close().unwrap();

        fixture.commit();
        let old = fixture.git(["rev-parse", "HEAD"]);
        let old = std::str::from_utf8(&old).unwrap().trim();
        fs::write(fixture.worktree.join("fixture.txt"), b"next version\n").unwrap();
        fixture.git(["commit", "-am", "second fixture"]);
        let new = fixture.git(["rev-parse", "HEAD"]);
        let new = std::str::from_utf8(&new).unwrap().trim();
        fixture.git(["update-ref", &format!("refs/replace/{old}"), new]);
        fixture.git(["pack-refs", "--all"]);
        let git = fixture.worktree.join(".git");
        let include = fixture.dir.join("outside-config");
        fs::write(&include, "[extensions]\n\trefstorage = reftable\n").unwrap();
        fs::OpenOptions::new()
            .append(true)
            .open(git.join("config"))
            .unwrap()
            .write_all(format!("[include]\n\tpath = {}\n", include.display()).as_bytes())
            .unwrap();
        fs::create_dir(git.join("hooks")).unwrap();
        fs::write(git.join("hooks/post-checkout"), b"fixture hook\n").unwrap();

        let snapshot = fixture.snapshot().unwrap();
        assert!(!snapshot.head_unborn());
        let private_git = snapshot.git_dir();
        let private_config = fs::read_to_string(private_git.join("config")).unwrap();
        assert!(!private_config.contains("include"));
        assert!(!private_git.join("hooks").exists());
        assert!(!private_git.join("refs/replace").exists());
        let packed = fs::read_to_string(private_git.join("packed-refs")).unwrap();
        assert!(!packed.contains("refs/replace"));
        assert!(packed.contains(&format!("{new} refs/heads/main")));
        snapshot.close().unwrap();
        fixture.assert_clean();
    }

    #[test]
    fn rejects_unsafe_sources_and_cleans_the_failed_copy() {
        let fixture = Fixture::new("sha1");
        let sentinel = fixture.dir.join("outside");
        fs::write(&sentinel, b"outside fixture").unwrap();
        let git = fixture.worktree.join(".git");
        let alternates = git.join("objects/info/alternates");
        for value in [sentinel.as_os_str().as_bytes(), b"../../outside"] {
            fs::write(&alternates, value).unwrap();
            fixture.assert_rejected("Alternates");
        }
        fs::remove_file(alternates).unwrap();
        let unsafe_ref = git.join("refs/heads/unsafe");
        symlink(&sentinel, &unsafe_ref).unwrap();
        fixture.assert_rejected("Symlinks");
        fs::remove_file(unsafe_ref).unwrap();
        let special_entry = fixture.worktree.join(".git/refs/heads/special-pipe");
        mkfifoat(CWD, &special_entry, Mode::RWXU).unwrap();
        fixture.assert_rejected("Entrada especial");
        fs::remove_file(special_entry).unwrap();
        let git_again = fixture.dir.join("moved");
        fs::rename(&git, &git_again).unwrap();
        symlink(git_again, git).unwrap();
        fixture.assert_rejected("Symlinks");
        assert_eq!(fs::read(&sentinel).unwrap(), b"outside fixture");
    }

    #[test]
    fn limits_copy_size_and_detects_metadata_replacement() {
        let fixture = Fixture::new("sha1");
        fixture.commit();
        let snapshot = fixture.snapshot().unwrap();
        let index = fixture.worktree.join(".git/index");
        let replaced = fs::read(&index).unwrap();
        fs::rename(&index, fixture.dir.join("old-index")).unwrap();
        fs::write(index, replaced).unwrap();
        let error = snapshot
            .verify(
                &fixture.root(),
                &fixture.cancel,
                Instant::now() + VERIFY_TIME,
            )
            .unwrap_err();
        assert!(error.message.contains("mudou"));
        snapshot.close().unwrap();
        let oversized_prefix = fixture.worktree.join(".git/objects/ff");
        fs::create_dir_all(&oversized_prefix).unwrap();
        File::create(oversized_prefix.join("f".repeat(38)))
            .unwrap()
            .set_len(MAX_BYTES + 1)
            .unwrap();
        fixture.assert_rejected("Limite de bytes");
    }

    #[test]
    fn rejects_corrupt_index_checksums_for_sha1_and_sha256() {
        for format in ["sha1", "sha256"] {
            let fixture = Fixture::new(format);
            fixture.commit();
            let index = fixture.worktree.join(".git/index");
            let mut bytes = fs::read(&index).unwrap();
            *bytes.last_mut().expect("index checksum") ^= 0xff;
            fs::write(index, bytes).unwrap();
            fixture.assert_rejected("índice Git inválida");
        }
    }

    #[test]
    fn rejects_metadata_with_too_many_entries_and_cleans_the_copy() {
        let fixture = Fixture::new("sha1");
        let heads = fixture.worktree.join(".git/refs/heads");
        for index in 0..=MAX_ENTRIES {
            fs::write(
                heads.join(format!("fixture-{index}")),
                "0000000000000000000000000000000000000000\n",
            )
            .unwrap();
        }
        fixture.assert_rejected("Limite de arquivos");
    }

    #[test]
    fn rejects_a_cross_mount_in_git_metadata() {
        const CHILD_REPO: &str = "ARP_GIT_SNAPSHOT_MOUNT_REPO";
        const CHILD_SOURCE: &str = "ARP_GIT_SNAPSHOT_MOUNT_SOURCE";
        if let (Some(repo), Some(source)) =
            (std::env::var_os(CHILD_REPO), std::env::var_os(CHILD_SOURCE))
        {
            let repo = PathBuf::from(repo);
            let source = PathBuf::from(source);
            let git = repo.join(".git");
            let refs = git.join("refs");
            let status = Command::new("/usr/bin/mount")
                .args(["--bind"])
                .arg(&source)
                .arg(refs)
                .status()
                .expect("mount disposable fixture in private namespace");
            assert!(status.success(), "bind mount failed: {status}");

            let root = File::open(&repo).unwrap();
            let scratch = repo.with_file_name("snapshots");
            let error = match GitSnapshot::create(
                &root,
                &scratch,
                &AtomicBool::new(false),
                Instant::now() + COPY_TIME,
            ) {
                Err(error) => error,
                Ok(snapshot) => {
                    snapshot.close().unwrap();
                    panic!("snapshot accepted a cross-mount Git metadata tree");
                }
            };
            assert!(error.message.contains("montagens cruzadas"), "{error:?}");
            assert_eq!(fs::read_dir(scratch).unwrap().count(), 0);
            return;
        }

        let fixture = Fixture::new("sha1");
        fixture.commit();
        let source = fixture.dir.join("external-refs");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("sentinel"), b"external mount sentinel").unwrap();
        let child = Command::new("/usr/bin/unshare")
            .args([
                "--user",
                "--map-root-user",
                "--mount",
                "--propagation",
                "private",
                "--fork",
            ])
            .arg(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "services::git_snapshot::tests::rejects_a_cross_mount_in_git_metadata",
                "--nocapture",
            ])
            .env(CHILD_REPO, &fixture.worktree)
            .env(CHILD_SOURCE, &source)
            .output()
            .expect("start mount-isolated test process");
        assert!(
            child.status.success(),
            "mount isolation probe failed: {}{}",
            String::from_utf8_lossy(&child.stdout),
            String::from_utf8_lossy(&child.stderr)
        );
        assert_eq!(
            fs::read(source.join("sentinel")).unwrap(),
            b"external mount sentinel"
        );
        fixture.assert_clean();
    }

    #[test]
    fn fails_and_cleans_when_private_tmpfs_runs_out_during_copy() {
        const CHILD_SOURCE: &str = "ARP_GIT_SNAPSHOT_FULL_SOURCE";
        const CHILD_ROOT: &str = "ARP_GIT_SNAPSHOT_FULL_ROOT";
        const CHILD_SCRATCH: &str = "ARP_GIT_SNAPSHOT_FULL_SCRATCH";
        if let (Some(source), Some(root), Some(scratch)) = (
            std::env::var_os(CHILD_SOURCE),
            std::env::var_os(CHILD_ROOT),
            std::env::var_os(CHILD_SCRATCH),
        ) {
            let source = PathBuf::from(source);
            let root = PathBuf::from(root);
            let scratch = PathBuf::from(scratch);
            let volume = scratch.parent().unwrap();
            fs::create_dir_all(volume).unwrap();
            let status = Command::new("/usr/bin/mount")
                .args([
                    "-t",
                    "tmpfs",
                    "-o",
                    "size=64m,nr_inodes=20000,mode=700",
                    "tmpfs",
                ])
                .arg(volume)
                .status()
                .expect("mount bounded disposable tmpfs");
            assert!(status.success(), "tmpfs mount failed: {status}");

            let root = File::open(root).unwrap();
            let budget = Budget {
                cancel: &AtomicBool::new(false),
                deadline: Instant::now() + COPY_TIME,
            };
            let temp = TempSnapshot::create(&scratch, &root, &budget).unwrap();
            let copied_path = scratch.join(&temp.name).join("partial-copy");
            let filler_path = scratch.join(&temp.name).join("filler");
            struct FillAfterFirstWrite {
                target: File,
                filler_path: PathBuf,
                reached_enospc: bool,
            }
            impl Write for FillAfterFirstWrite {
                fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                    let written = self.target.write(bytes)?;
                    if !self.reached_enospc {
                        let mut filler = File::create(&self.filler_path)?;
                        let block = [0xa5; 1024 * 1024];
                        loop {
                            match filler.write_all(&block) {
                                Ok(()) => (),
                                Err(error) if error.raw_os_error() == Some(28) => {
                                    self.reached_enospc = true;
                                    break;
                                }
                                Err(error) => return Err(error),
                            }
                        }
                    }
                    Ok(written)
                }

                fn flush(&mut self) -> std::io::Result<()> {
                    self.target.flush()
                }
            }

            let output = File::create(&copied_path).unwrap();
            let mut writer = FillAfterFirstWrite {
                target: output,
                filler_path,
                reached_enospc: false,
            };
            let source_file = File::open(&source).unwrap();
            let mut copy = RepositoryCopy {
                manifest: Vec::new(),
                bytes: 0,
                oid_len: 40,
                budget,
            };
            let error = copy
                .copy_file(
                    Path::new("fixture-source"),
                    &source_file,
                    MAX_BYTES,
                    &mut writer,
                )
                .unwrap_err();
            assert_eq!(error.code, GitErrorCode::LimitExceeded, "{error:?}");
            assert!(writer.reached_enospc);
            assert!(fs::metadata(&copied_path).unwrap().len() > 0);
            assert_eq!(copy.bytes, 0, "partial copies are not counted as complete");
            drop(writer);
            drop(source_file);
            temp.close().unwrap();
            assert_eq!(fs::read_dir(&scratch).unwrap().count(), 0);
            return;
        }

        let fixture = Fixture::new("sha1");
        let source = fixture.dir.join("copy-source");
        fs::write(&source, vec![0x53; 64 * 1024]).unwrap();
        let scratch = fixture.dir.join("tmpfs-volume/snapshots");
        let child = Command::new("/usr/bin/unshare")
            .args([
                "--user",
                "--map-root-user",
                "--mount",
                "--propagation",
                "private",
                "--fork",
            ])
            .arg(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "services::git_snapshot::tests::fails_and_cleans_when_private_tmpfs_runs_out_during_copy",
                "--nocapture",
            ])
            .env(CHILD_SOURCE, &source)
            .env(CHILD_ROOT, &fixture.worktree)
            .env(CHILD_SCRATCH, &scratch)
            .output()
            .expect("start tmpfs exhaustion test in private mount namespace");
        assert!(
            child.status.success(),
            "tmpfs exhaustion probe failed: {}{}",
            String::from_utf8_lossy(&child.stdout),
            String::from_utf8_lossy(&child.stderr)
        );
        assert!(!scratch.exists());
    }

    #[test]
    fn verification_detects_added_refs_and_objects() {
        let fixture = Fixture::new("sha1");
        fixture.commit();
        let snapshot = fixture.snapshot().unwrap();
        let added_ref = fixture.worktree.join(format!(
            ".git/refs/heads/added-during-read-{}",
            uuid::Uuid::new_v4()
        ));
        fs::write(added_ref, "0000000000000000000000000000000000000000\n").unwrap();
        assert_eq!(
            snapshot
                .verify(
                    &fixture.root(),
                    &fixture.cancel,
                    Instant::now() + VERIFY_TIME,
                )
                .unwrap_err()
                .code,
            GitErrorCode::ToolFailed
        );
        snapshot.close().unwrap();

        let snapshot = fixture.snapshot().unwrap();
        let (prefix, suffix) = (0..=255)
            .map(|value| format!("{value:02x}"))
            .find_map(|prefix| {
                let path = fixture
                    .worktree
                    .join(format!(".git/objects/{prefix}/{}", "0".repeat(38)));
                (!path.exists()).then_some((prefix, path))
            })
            .expect("unused loose object name");
        let object_prefix = fixture.worktree.join(format!(".git/objects/{prefix}"));
        fs::create_dir_all(&object_prefix).unwrap();
        fs::write(suffix, b"new object entry").unwrap();
        assert_eq!(
            snapshot
                .verify(
                    &fixture.root(),
                    &fixture.cancel,
                    Instant::now() + VERIFY_TIME,
                )
                .unwrap_err()
                .code,
            GitErrorCode::ToolFailed
        );
        snapshot.close().unwrap();
        fixture.assert_clean();
    }

    #[test]
    fn concurrent_ref_symlink_swaps_never_copy_external_contents() {
        let fixture = Fixture::new("sha1");
        fixture.commit();
        let reference = fixture.worktree.join(".git/refs/heads/main");
        let expected = fs::read(&reference).unwrap();
        let sentinel = fixture.dir.join("external-ref-sentinel");
        fs::write(&sentinel, b"EXTERNAL_SECRET_SENTINEL\n").unwrap();
        let swapping = Arc::new(AtomicBool::new(true));
        let thread_swapping = Arc::clone(&swapping);
        let thread_reference = reference.clone();
        let thread_sentinel = sentinel.clone();
        let thread_expected = expected.clone();
        let swapper = thread::spawn(move || {
            let link = thread_reference.with_file_name("main.swap-link");
            let replacement = thread_reference.with_file_name("main.swap-file");
            for _ in 0..200 {
                let _ = fs::remove_file(&link);
                symlink(&thread_sentinel, &link).unwrap();
                fs::rename(&link, &thread_reference).unwrap();
                fs::write(&replacement, &thread_expected).unwrap();
                fs::rename(&replacement, &thread_reference).unwrap();
                thread::yield_now();
            }
            thread_swapping.store(false, Ordering::Release);
        });

        let mut attempts = 0;
        while swapping.load(Ordering::Acquire) || attempts < 10 {
            attempts += 1;
            match fixture.snapshot() {
                Ok(snapshot) => {
                    let copied = fs::read(snapshot.git_dir().join("refs/heads/main")).unwrap();
                    assert_eq!(copied, expected);
                    assert!(
                        !copied
                            .windows(b"EXTERNAL_SECRET_SENTINEL".len())
                            .any(|window| window == b"EXTERNAL_SECRET_SENTINEL")
                    );
                    snapshot.close().unwrap();
                }
                Err(error) => assert!(!error.message.contains("EXTERNAL_SECRET_SENTINEL")),
            }
        }
        swapper.join().unwrap();
        assert!(attempts >= 10);
        assert_eq!(fs::read(&reference).unwrap(), expected);
        assert_eq!(fs::read(&sentinel).unwrap(), b"EXTERNAL_SECRET_SENTINEL\n");
        fixture.assert_clean();
    }

    #[test]
    fn hardlink_is_read_only_through_its_authorized_git_name() {
        let fixture = Fixture::new("sha1");
        fixture.commit();
        let head = fixture.git(["rev-parse", "HEAD"]);
        let sentinel = fixture.dir.join("outside-ref-inode");
        fs::write(&sentinel, &head).unwrap();
        let authorized_name = fixture.worktree.join(".git/refs/heads/linked");
        fs::hard_link(&sentinel, &authorized_name).unwrap();

        let snapshot = fixture.snapshot().unwrap();
        assert_eq!(
            fs::read(snapshot.git_dir().join("refs/heads/linked")).unwrap(),
            head
        );
        snapshot.close().unwrap();
        assert_eq!(fs::read(&sentinel).unwrap(), head);
        fixture.assert_clean();
    }

    #[test]
    fn cancellation_inside_a_copy_stops_before_the_next_chunk() {
        struct CancelOnWrite<'a>(&'a AtomicBool);

        impl Write for CancelOnWrite<'_> {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0.store(true, Ordering::Release);
                Ok(bytes.len())
            }

            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }

        let fixture = Fixture::new("sha1");
        let source = fixture.worktree.join("large-fixture");
        fs::write(&source, vec![1; 64 * 1024]).unwrap();
        let node = File::open(source).unwrap();
        let mut copy = RepositoryCopy {
            manifest: Vec::new(),
            bytes: 0,
            oid_len: 40,
            budget: Budget {
                cancel: &fixture.cancel,
                deadline: Instant::now() + COPY_TIME,
            },
        };
        let error = copy
            .copy_file(
                Path::new("large-fixture"),
                &node,
                MAX_BYTES,
                &mut CancelOnWrite(&fixture.cancel),
            )
            .unwrap_err();
        assert_eq!(error.code, GitErrorCode::Cancelled);
        assert_eq!(copy.bytes, 0);
    }

    #[test]
    fn expired_copy_deadline_returns_timeout_without_partial_output() {
        let fixture = Fixture::new("sha1");
        let source = fixture.worktree.join("deadline-source");
        fs::write(&source, vec![1; 64 * 1024]).unwrap();
        let node = File::open(source).unwrap();
        let mut copy = RepositoryCopy {
            manifest: Vec::new(),
            bytes: 0,
            oid_len: 40,
            budget: Budget {
                cancel: &fixture.cancel,
                deadline: Instant::now() - Duration::from_millis(1),
            },
        };
        let mut output = Vec::new();
        let error = copy
            .copy_file(Path::new("deadline-source"), &node, MAX_BYTES, &mut output)
            .unwrap_err();
        assert_eq!(error.code, GitErrorCode::Timeout);
        assert!(output.is_empty());
        assert_eq!(copy.bytes, 0);
    }

    #[test]
    fn reports_enospc_from_a_temporary_copy_writer() {
        struct FailAfterFirstChunk(usize);

        impl Write for FailAfterFirstChunk {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0 += 1;
                if self.0 == 2 {
                    return Err(std::io::Error::from_raw_os_error(28));
                }
                Ok(bytes.len())
            }

            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }

        let fixture = Fixture::new("sha1");
        let source = fixture.worktree.join("large-fixture");
        fs::write(&source, vec![1; 64 * 1024]).unwrap();
        let node = File::open(source).unwrap();
        let mut copy = RepositoryCopy {
            manifest: Vec::new(),
            bytes: 0,
            oid_len: 40,
            budget: Budget {
                cancel: &fixture.cancel,
                deadline: Instant::now() + COPY_TIME,
            },
        };
        let error = copy
            .copy_file(
                Path::new("large-fixture"),
                &node,
                MAX_BYTES,
                &mut FailAfterFirstChunk(0),
            )
            .unwrap_err();
        assert_eq!(error.code, GitErrorCode::LimitExceeded);
        assert_eq!(copy.bytes, 0);
    }

    #[test]
    fn recovers_orphan_but_preserves_an_active_snapshot() {
        const CHILD_DIR: &str = "ARP_GIT_SNAPSHOT_ORPHAN_TEST_DIR";
        const CHILD_EXIT: i32 = 42;
        if let Some(path) = std::env::var_os(CHILD_DIR) {
            let dir = PathBuf::from(path);
            let snapshot = GitSnapshot::create(
                &File::open(dir.join("repo")).unwrap(),
                &dir.join("snapshots"),
                &AtomicBool::new(false),
                Instant::now() + COPY_TIME,
            )
            .unwrap();
            assert!(snapshot.git_dir().is_dir());
            // Exiting the subprocess releases the lock without running `Drop`.
            std::process::exit(CHILD_EXIT);
        }

        let fixture = Fixture::new("sha1");
        let active = fixture.snapshot().unwrap();
        let child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "services::git_snapshot::tests::recovers_orphan_but_preserves_an_active_snapshot",
            ])
            .env(CHILD_DIR, &fixture.dir)
            .output()
            .unwrap();
        assert_eq!(child.status.code(), Some(CHILD_EXIT), "{child:?}");
        let active_path = active.git_dir().parent().unwrap();
        let orphan = fs::read_dir(&fixture.scratch)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| path != active_path)
            .expect("the exited process left an orphan snapshot");
        let other = fixture.snapshot().unwrap();
        assert!(active.git_dir().is_dir());
        assert!(!orphan.exists());
        active.close().unwrap();
        other.close().unwrap();
        fixture.assert_clean();
    }

    #[test]
    fn reports_cleanup_errors_without_following_links() {
        let fixture = Fixture::new("sha1");
        let sentinel = fixture.dir.join("outside");
        fs::write(&sentinel, b"outside fixture").unwrap();
        let snapshot = fixture.snapshot().unwrap();
        let unsafe_entry = snapshot.git_dir().join("unsafe");
        symlink(&sentinel, &unsafe_entry).unwrap();
        assert_eq!(
            snapshot.close().unwrap_err().code,
            GitErrorCode::CleanupFailed
        );
        assert_eq!(fs::read(&sentinel).unwrap(), b"outside fixture");
        fs::remove_file(unsafe_entry).unwrap();
        fixture.snapshot().unwrap().close().unwrap();
        fixture.assert_clean();
    }

    #[test]
    fn measures_copy_and_cleanup_for_small_and_packed_fixtures() {
        fn file_totals(dir: &Path) -> (usize, u64) {
            let mut total = (0, 0);
            for entry in fs::read_dir(dir).unwrap() {
                let entry = entry.unwrap();
                let metadata = entry.metadata().unwrap();
                let counts = if metadata.is_dir() {
                    file_totals(&entry.path())
                } else {
                    (1, metadata.len())
                };
                total.0 += counts.0;
                total.1 += counts.1;
            }
            total
        }

        let fixture = Fixture::new("sha1");
        fixture.commit();
        let measure = |label| {
            let start = Instant::now();
            let snapshot = fixture.snapshot().unwrap();
            let create = start.elapsed();
            let (files, bytes) = file_totals(snapshot.git_dir());
            let start = Instant::now();
            snapshot
                .verify(
                    &fixture.root(),
                    &fixture.cancel,
                    Instant::now() + VERIFY_TIME,
                )
                .unwrap();
            let verify = start.elapsed();
            let start = Instant::now();
            snapshot.close().unwrap();
            let close = start.elapsed();
            fixture.assert_clean();
            eprintln!(
                "{label}: {files} files, {bytes} bytes, create {create:?}, verify {verify:?}, close {close:?}"
            );
            bytes
        };
        assert!(measure("small loose") < 1024);

        let length = 16 * 1024 * 1024;
        let mut bytes = vec![0; length];
        let mut state = 0x219e_1b52_19be_2e6b_u64;
        for chunk in bytes.as_chunks_mut::<8>().0 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            chunk.copy_from_slice(&state.to_le_bytes());
        }
        fs::write(fixture.worktree.join("large.bin"), bytes).unwrap();
        fixture.git(["add", "--", "large.bin"]);
        fixture.git(["commit", "-m", "large fixture"]);
        fixture.git(["-c", "core.compression=1", "gc", "--quiet"]);
        assert!(measure("16 MiB packed") >= length as u64);
    }

    #[test]
    fn split_index_is_rejected_and_intent_to_add_is_path_specific() {
        let fixture = Fixture::new("sha1");
        fixture.commit();
        fs::write(fixture.worktree.join("intent.txt"), b"pending\n").unwrap();
        fixture.git(["add", "-N", "intent.txt"]);
        let snapshot = fixture.snapshot().unwrap();
        assert!(
            snapshot
                .check_index_path("intent.txt")
                .unwrap_err()
                .message
                .contains("intent-to-add")
        );
        snapshot.check_index_path("fixture.txt").unwrap();
        snapshot.close().unwrap();
        fixture.git(["update-index", "--split-index"]);
        fixture.assert_rejected("Split index");
    }
}
