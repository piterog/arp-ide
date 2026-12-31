//! Bounded, in-memory partial-selection preview. No filesystem or IPC access.
//!
//! This is a building block only: callers must bind the plan to an authorized
//! workspace and immutable revisions before offering any mutation.
use std::{
    collections::{HashMap, HashSet},
    path::{Component, Path},
    time::{Duration, Instant},
};

use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::core::workspace::WorkspaceId;
use crate::services::git::GitComparisonScope;

pub(crate) const MAX_INPUT_BYTES: usize = 128 * 1024;
const UTF8_BOM: &[u8] = b"\xef\xbb\xbf";
const MAX_LINES: usize = 512;
const MAX_OUTPUT_BYTES: usize = 2 * MAX_INPUT_BYTES;
const MAX_SESSIONS: usize = 16;
const MAX_SESSIONS_PER_WORKSPACE: usize = 4;
const MAX_PREVIEWS_PER_SESSION: usize = 128;
const SESSION_TTL: Duration = Duration::from_secs(5 * 60);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionError {
    UnsupportedText,
    LimitExceeded,
    InvalidSelection,
    Ambiguous,
    IdentifierUnavailable,
    UnsupportedAttributes,
    InvalidAttributeData,
    InvalidIndexData,
}

/// Compare bounded `git ls-files --stage -z` reports. This does not inspect
/// index flags or extensions and cannot by itself authorize an index write.
pub fn verify_prepared_index_entries(
    before: &[u8],
    after: &[u8],
    target: &[u8],
    expected_oid: &[u8],
) -> Result<(), SelectionError> {
    const MAX_REPORT: usize = 4 * 1024 * 1024;
    if before.len() > MAX_REPORT || after.len() > MAX_REPORT {
        return Err(SelectionError::LimitExceeded);
    }
    if target.is_empty()
        || target.contains(&0)
        || !matches!(expected_oid.len(), 40 | 64)
        || !expected_oid.iter().all(u8::is_ascii_hexdigit)
    {
        return Err(SelectionError::InvalidIndexData);
    }
    type IndexEntries<'a> = HashMap<&'a [u8], (&'a [u8], &'a [u8])>;
    fn parse(report: &[u8]) -> Result<IndexEntries<'_>, SelectionError> {
        let mut entries = HashMap::new();
        let body = report
            .strip_suffix(&[0])
            .ok_or(SelectionError::InvalidIndexData)?;
        for record in body.split(|byte| *byte == 0) {
            let separator = record
                .iter()
                .position(|byte| *byte == b'\t')
                .ok_or(SelectionError::InvalidIndexData)?;
            let (header, path_with_tab) = record.split_at(separator);
            let path = &path_with_tab[1..];
            let mut parts = header.split(|byte| *byte == b' ');
            let mode = parts.next().ok_or(SelectionError::InvalidIndexData)?;
            let oid = parts.next().ok_or(SelectionError::InvalidIndexData)?;
            let stage = parts.next().ok_or(SelectionError::InvalidIndexData)?;
            if parts.next().is_some()
                || !matches!(mode, b"100644" | b"100755" | b"120000" | b"160000")
                || !matches!(oid.len(), 40 | 64)
                || !oid.iter().all(u8::is_ascii_hexdigit)
                || stage != b"0"
                || path.is_empty()
                || entries.insert(path, (mode, oid)).is_some()
            {
                return Err(SelectionError::InvalidIndexData);
            }
        }
        Ok(entries)
    }
    let old = parse(before)?;
    let new = parse(after)?;
    let (old_mode, _) = old.get(target).ok_or(SelectionError::InvalidIndexData)?;
    let (new_mode, new_oid) = new.get(target).ok_or(SelectionError::InvalidIndexData)?;
    if !matches!(*old_mode, b"100644" | b"100755")
        || old
            .values()
            .chain(new.values())
            .any(|(_, oid)| oid.len() != expected_oid.len())
        || old.len() != new.len()
        || old_mode != new_mode
        || *new_oid != expected_oid
        || old
            .iter()
            .any(|(path, entry)| *path != target && new.get(path) != Some(entry))
    {
        return Err(SelectionError::InvalidIndexData);
    }
    Ok(())
}

/// Checks only a fixed `git check-attr -z` report. Success does not establish
/// how the report was captured, cover Git configuration, or authorize writing.
pub fn inspect_attribute_report(path: &str, report: &[u8]) -> Result<(), SelectionError> {
    const ATTRIBUTES: [&[u8]; 6] = [
        b"filter",
        b"text",
        b"eol",
        b"working-tree-encoding",
        b"ident",
        b"crlf",
    ];
    if path.is_empty() || path.len() >= 4096 || path.contains('\0') {
        return Err(SelectionError::InvalidAttributeData);
    }
    if report.len() > 64 * 1024 {
        return Err(SelectionError::LimitExceeded);
    }
    let body = report
        .strip_suffix(&[0])
        .ok_or(SelectionError::InvalidAttributeData)?;
    let fields = body.split(|byte| *byte == 0).collect::<Vec<_>>();
    if fields.len() != ATTRIBUTES.len() * 3 {
        return Err(SelectionError::InvalidAttributeData);
    }
    let mut seen = HashSet::new();
    let mut unsupported = false;
    for record in fields.as_chunks::<3>().0 {
        if record[0] != path.as_bytes()
            || !ATTRIBUTES.contains(&record[1])
            || !seen.insert(record[1])
        {
            return Err(SelectionError::InvalidAttributeData);
        }
        unsupported |= record[2] != b"unspecified";
    }
    if unsupported {
        Err(SelectionError::UnsupportedAttributes)
    } else {
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditKind {
    Add,
    Remove,
}

#[derive(Clone)]
pub struct SelectionEdit {
    pub id: String,
    pub hunk_id: String,
    pub kind: EditKind,
    pub line: String,
}

impl std::fmt::Debug for SelectionEdit {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SelectionEdit")
            .field("kind", &self.kind)
            .finish_non_exhaustive()
    }
}

enum Step {
    Keep(String),
    Change(usize),
}

pub struct SelectionPlan {
    bom: bool,
    edits: Vec<SelectionEdit>,
    steps: Vec<Step>,
}

impl std::fmt::Debug for SelectionPlan {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SelectionPlan")
            .field("edit_count", &self.edits.len())
            .finish_non_exhaustive()
    }
}

impl SelectionPlan {
    pub fn new(source: &[u8], target: &[u8]) -> Result<Self, SelectionError> {
        if source.len() > MAX_INPUT_BYTES || target.len() > MAX_INPUT_BYTES {
            return Err(SelectionError::LimitExceeded);
        }
        let bom = source.starts_with(UTF8_BOM);
        if bom != target.starts_with(UTF8_BOM) {
            return Err(SelectionError::UnsupportedText);
        }
        let source = if bom {
            &source[UTF8_BOM.len()..]
        } else {
            source
        };
        let target = if bom {
            &target[UTF8_BOM.len()..]
        } else {
            target
        };
        let source = text_lines(source)?;
        let target = text_lines(target)?;
        let columns = target.len() + 1;
        let mut lcs = vec![0u16; (source.len() + 1) * columns];
        for left in (0..source.len()).rev() {
            for right in (0..target.len()).rev() {
                lcs[left * columns + right] = if source[left] == target[right] {
                    1 + lcs[(left + 1) * columns + right + 1]
                } else {
                    lcs[(left + 1) * columns + right].max(lcs[left * columns + right + 1])
                };
            }
        }
        let (mut left, mut right) = (0, 0);
        let mut edits = Vec::new();
        let mut steps = Vec::new();
        let mut active_hunk = None;
        while left < source.len() || right < target.len() {
            if left < source.len() && right < target.len() && source[left] == target[right] {
                steps.push(Step::Keep(source[left].to_owned()));
                active_hunk = None;
                left += 1;
                right += 1;
            } else if left < source.len()
                && (right == target.len()
                    || lcs[(left + 1) * columns + right] >= lcs[left * columns + right + 1])
            {
                push_change(
                    &mut edits,
                    &mut steps,
                    &mut active_hunk,
                    EditKind::Remove,
                    source[left],
                )?;
                left += 1;
            } else {
                push_change(
                    &mut edits,
                    &mut steps,
                    &mut active_hunk,
                    EditKind::Add,
                    target[right],
                )?;
                right += 1;
            }
        }
        Ok(Self { bom, edits, steps })
    }

    pub fn edits(&self) -> &[SelectionEdit] {
        &self.edits
    }

    /// Returns exact bytes for selected edits; it never applies them to a repository.
    pub fn preview(&self, selected: &[String]) -> Result<Vec<u8>, SelectionError> {
        if selected.is_empty()
            || selected.len() > self.edits.len()
            || selected.iter().any(|id| id.len() != 36)
        {
            return Err(SelectionError::InvalidSelection);
        }
        let ids: HashSet<&str> = selected.iter().map(String::as_str).collect();
        if ids.len() != selected.len()
            || ids
                .iter()
                .any(|id| !self.edits.iter().any(|edit| edit.id == *id))
        {
            return Err(SelectionError::InvalidSelection);
        }
        let mut result = if self.bom {
            UTF8_BOM.to_vec()
        } else {
            Vec::new()
        };
        let prefix_len = result.len();
        for step in &self.steps {
            let line = match step {
                Step::Keep(line) => Some(line.as_str()),
                Step::Change(index) => {
                    let edit = &self.edits[*index];
                    let chosen = ids.contains(edit.id.as_str());
                    match edit.kind {
                        EditKind::Add if chosen => Some(edit.line.as_str()),
                        EditKind::Remove if !chosen => Some(edit.line.as_str()),
                        _ => None,
                    }
                }
            };
            if let Some(line) = line {
                // A logical line without a terminator may only remain at EOF.
                if result.len() > prefix_len && result.last() != Some(&b'\n') {
                    return Err(SelectionError::Ambiguous);
                }
                if result.len() + line.len() > MAX_OUTPUT_BYTES {
                    return Err(SelectionError::LimitExceeded);
                }
                result.extend_from_slice(line.as_bytes());
            }
        }
        Ok(result)
    }
}

fn text_lines(bytes: &[u8]) -> Result<Vec<&str>, SelectionError> {
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(SelectionError::LimitExceeded);
    }
    if bytes.contains(&0) {
        return Err(SelectionError::UnsupportedText);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| SelectionError::UnsupportedText)?;
    let lines: Vec<_> = text.split_inclusive('\n').collect();
    if lines.len() > MAX_LINES {
        return Err(SelectionError::LimitExceeded);
    }
    Ok(lines)
}

fn push_change(
    existing: &mut Vec<SelectionEdit>,
    steps: &mut Vec<Step>,
    active_hunk: &mut Option<String>,
    kind: EditKind,
    line: &str,
) -> Result<(), SelectionError> {
    if active_hunk.is_none() {
        let mut fresh = None;
        for _ in 0..8 {
            let id = Uuid::new_v4().to_string();
            if existing
                .iter()
                .all(|entry| entry.hunk_id != id && entry.id != id)
            {
                fresh = Some(id);
                break;
            }
        }
        *active_hunk = Some(fresh.ok_or(SelectionError::IdentifierUnavailable)?);
    }
    for _ in 0..8 {
        let id = Uuid::new_v4().to_string();
        if active_hunk.as_deref() != Some(id.as_str())
            && existing
                .iter()
                .all(|entry| entry.id != id && entry.hunk_id != id)
        {
            steps.push(Step::Change(existing.len()));
            existing.push(SelectionEdit {
                id,
                hunk_id: active_hunk
                    .as_ref()
                    .ok_or(SelectionError::IdentifierUnavailable)?
                    .clone(),
                kind,
                line: line.to_owned(),
            });
            return Ok(());
        }
    }
    Err(SelectionError::IdentifierUnavailable)
}

/// Constructed by the trusted backend after checking the window and workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionOwner {
    pub window: String,
    pub workspace: WorkspaceId,
    pub trust_generation: u64,
}

/// Observed again by the backend before a preview or any later mutation.
#[derive(Clone, PartialEq, Eq)]
pub struct SelectionView {
    pub repository: (u64, u64),
    pub git_directory: (u64, u64),
    pub path_digest: [u8; 32],
    pub file_identity: (u64, u64),
    /// Git index/tree mode, independently checked against the working file.
    pub file_mode: u32,
    pub file_times: (i64, i64, i64, i64),
    pub head: Option<String>,
    pub head_reference_digest: [u8; 32],
    pub index_digest: [u8; 32],
    pub worktree_digest: [u8; 32],
    pub source_content_digest: [u8; 32],
    pub target_content_digest: [u8; 32],
    /// None permits preview only; a verified policy is required for confirmation.
    pub policy_digest: Option<[u8; 32]>,
    pub scope: GitComparisonScope,
}

impl std::fmt::Debug for SelectionView {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SelectionView")
            .field("scope", &self.scope)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionSessionError {
    Unauthorized,
    Stale,
    LimitExceeded,
    IdentifierUnavailable,
    InvalidView,
    UnverifiedPolicy,
    UnboundTarget,
    InvalidSelection(SelectionError),
}

struct SelectionSession {
    owner: SelectionOwner,
    view: SelectionView,
    expires: Instant,
    plan: SelectionPlan,
    path: Option<String>,
    prepared: Option<PreparedPreview>,
    issued_previews: HashSet<String>,
}

struct PreparedPreview {
    token: String,
    bytes: Vec<u8>,
}

/// A consumed preview and the backend state that must still be revalidated.
#[derive(PartialEq, Eq)]
pub struct ConfirmedSelection {
    owner: SelectionOwner,
    view: SelectionView,
    path: String,
    bytes: Vec<u8>,
}

impl std::fmt::Debug for ConfirmedSelection {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ConfirmedSelection")
            .field("byte_count", &self.bytes.len())
            .finish_non_exhaustive()
    }
}

impl ConfirmedSelection {
    pub fn into_parts(self) -> (SelectionOwner, SelectionView, String, Vec<u8>) {
        (self.owner, self.view, self.path, self.bytes)
    }
}

/// In-memory session storage. Authentication and current revisions must be
/// obtained independently by the backend, never accepted from the WebView.
#[derive(Default)]
pub struct SelectionRegistry {
    sessions: HashMap<String, SelectionSession>,
}

impl SelectionRegistry {
    pub fn create(
        &mut self,
        owner: SelectionOwner,
        view: SelectionView,
        plan: SelectionPlan,
    ) -> Result<String, SelectionSessionError> {
        self.remove_expired();
        if owner.window.is_empty()
            || owner.window.len() > 128
            || owner.window.chars().any(char::is_control)
        {
            return Err(SelectionSessionError::Unauthorized);
        }
        if plan.edits().is_empty() {
            return Err(SelectionSessionError::InvalidSelection(
                SelectionError::InvalidSelection,
            ));
        }
        if !matches!(view.file_mode, 0o100644 | 0o100755)
            || !view.head.as_ref().is_some_and(|oid| {
                matches!(oid.len(), 40 | 64) && oid.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
        {
            return Err(SelectionSessionError::InvalidView);
        }
        if self.sessions.len() >= MAX_SESSIONS
            || self
                .sessions
                .values()
                .filter(|session| session.owner.workspace == owner.workspace)
                .count()
                >= MAX_SESSIONS_PER_WORKSPACE
        {
            return Err(SelectionSessionError::LimitExceeded);
        }
        let token = Uuid::new_v4().to_string();
        if self.sessions.contains_key(&token) {
            return Err(SelectionSessionError::IdentifierUnavailable);
        }
        self.sessions.insert(
            token.clone(),
            SelectionSession {
                owner,
                view,
                expires: Instant::now() + SESSION_TTL,
                plan,
                path: None,
                prepared: None,
                issued_previews: HashSet::new(),
            },
        );
        Ok(token)
    }

    /// Binds a backend-validated path to the session; it is never accepted from
    /// the WebView when a preview or confirmation is requested.
    pub fn create_bound(
        &mut self,
        owner: SelectionOwner,
        view: SelectionView,
        path: String,
        plan: SelectionPlan,
    ) -> Result<String, SelectionSessionError> {
        if path.is_empty()
            || path.len() >= 4096
            || path.starts_with(':')
            || path.contains('\0')
            || path
                .split('/')
                .any(|part| matches!(part, "" | "." | ".." | ".git"))
            || Path::new(&path)
                .components()
                .any(|part| !matches!(part, Component::Normal(_)))
            || <[u8; 32]>::from(Sha256::digest(path.as_bytes())) != view.path_digest
        {
            return Err(SelectionSessionError::InvalidView);
        }
        let token = self.create(owner, view, plan)?;
        let session = self
            .sessions
            .get_mut(&token)
            .ok_or(SelectionSessionError::IdentifierUnavailable)?;
        session.path = Some(path);
        Ok(token)
    }

    /// Starts a new preview and invalidates any earlier confirmation first.
    pub fn begin_preview(
        &mut self,
        token: &str,
        owner: &SelectionOwner,
    ) -> Result<(String, GitComparisonScope), SelectionSessionError> {
        self.authorize_owner(token, owner)?;
        let session = self
            .sessions
            .get_mut(token)
            .ok_or(SelectionSessionError::Unauthorized)?;
        let path = session
            .path
            .clone()
            .ok_or(SelectionSessionError::UnboundTarget)?;
        session.prepared = None;
        Ok((path, session.view.scope))
    }

    fn preview(
        &mut self,
        token: &str,
        owner: &SelectionOwner,
        current: &SelectionView,
        selected: &[String],
    ) -> Result<Vec<u8>, SelectionSessionError> {
        self.authorize(token, owner, current)?;
        self.sessions
            .get(token)
            .ok_or(SelectionSessionError::Unauthorized)?
            .plan
            .preview(selected)
            .map_err(SelectionSessionError::InvalidSelection)
    }

    /// Replaces the previous preview; callers must show these exact bytes.
    pub fn prepare(
        &mut self,
        token: &str,
        owner: &SelectionOwner,
        current: &SelectionView,
        selected: &[String],
    ) -> Result<(String, Vec<u8>), SelectionSessionError> {
        self.authorize(token, owner, current)?;
        self.sessions
            .get_mut(token)
            .ok_or(SelectionSessionError::Unauthorized)?
            .prepared = None;
        let bytes = self.preview(token, owner, current, selected)?;
        let session = self
            .sessions
            .get_mut(token)
            .ok_or(SelectionSessionError::Unauthorized)?;
        if session.issued_previews.len() >= MAX_PREVIEWS_PER_SESSION {
            return Err(SelectionSessionError::LimitExceeded);
        }
        let preview_token = Uuid::new_v4().to_string();
        if !session.issued_previews.insert(preview_token.clone()) {
            return Err(SelectionSessionError::IdentifierUnavailable);
        }
        session.prepared = Some(PreparedPreview {
            token: preview_token.clone(),
            bytes: bytes.clone(),
        });
        Ok((preview_token, bytes))
    }

    /// Consumes only the exact prepared preview, without writing the index.
    /// A caller must reauthorize and revalidate again around any eventual write.
    pub fn take_confirmed_preview(
        &mut self,
        token: &str,
        owner: &SelectionOwner,
        current: &SelectionView,
        preview_token: &str,
    ) -> Result<ConfirmedSelection, SelectionSessionError> {
        self.authorize(token, owner, current)?;
        if current.policy_digest.is_none() {
            return Err(SelectionSessionError::UnverifiedPolicy);
        }
        if self
            .sessions
            .get(token)
            .and_then(|session| session.path.as_ref())
            .is_none()
        {
            return Err(SelectionSessionError::UnboundTarget);
        }
        if preview_token.len() != 36
            || !self
                .sessions
                .get(token)
                .and_then(|session| session.prepared.as_ref())
                .is_some_and(|prepared| prepared.token == preview_token)
        {
            return Err(SelectionSessionError::Unauthorized);
        }
        let session = self
            .sessions
            .remove(token)
            .ok_or(SelectionSessionError::Unauthorized)?;
        Ok(ConfirmedSelection {
            owner: session.owner,
            view: session.view,
            path: session.path.ok_or(SelectionSessionError::UnboundTarget)?,
            bytes: session
                .prepared
                .ok_or(SelectionSessionError::Unauthorized)?
                .bytes,
        })
    }

    fn authorize(
        &mut self,
        token: &str,
        owner: &SelectionOwner,
        current: &SelectionView,
    ) -> Result<(), SelectionSessionError> {
        self.authorize_owner(token, owner)?;
        let session = self
            .sessions
            .get(token)
            .ok_or(SelectionSessionError::Unauthorized)?;
        if session.view != *current {
            self.sessions.remove(token);
            return Err(SelectionSessionError::Stale);
        }
        Ok(())
    }

    fn authorize_owner(
        &mut self,
        token: &str,
        owner: &SelectionOwner,
    ) -> Result<(), SelectionSessionError> {
        self.remove_expired();
        if token.len() != 36 {
            return Err(SelectionSessionError::Unauthorized);
        }
        let session = self
            .sessions
            .get(token)
            .ok_or(SelectionSessionError::Unauthorized)?;
        if session.owner.window != owner.window || session.owner.workspace != owner.workspace {
            return Err(SelectionSessionError::Unauthorized);
        }
        if session.owner.trust_generation != owner.trust_generation {
            self.sessions.remove(token);
            return Err(SelectionSessionError::Stale);
        }
        Ok(())
    }

    pub fn forget_workspace(&mut self, workspace: WorkspaceId) {
        self.sessions
            .retain(|_, session| session.owner.workspace != workspace);
    }

    pub fn discard(
        &mut self,
        token: &str,
        owner: &SelectionOwner,
    ) -> Result<(), SelectionSessionError> {
        self.remove_expired();
        if token.len() != 36 {
            return Err(SelectionSessionError::Unauthorized);
        }
        match self.sessions.get(token) {
            Some(session) if session.owner != *owner => Err(SelectionSessionError::Unauthorized),
            Some(_) => {
                self.sessions.remove(token);
                Ok(())
            }
            None => Ok(()),
        }
    }

    fn remove_expired(&mut self) {
        let now = Instant::now();
        self.sessions.retain(|_, session| session.expires > now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expired_session_is_removed_before_preview() {
        let workspace: WorkspaceId =
            serde_json::from_value(serde_json::json!(Uuid::new_v4())).unwrap();
        let owner = SelectionOwner {
            window: "main".into(),
            workspace,
            trust_generation: 1,
        };
        let view = SelectionView {
            repository: (1, 2),
            git_directory: (1, 4),
            path_digest: [1; 32],
            file_identity: (1, 3),
            file_mode: 0o100644,
            file_times: (1, 2, 3, 4),
            head: Some("a".repeat(40)),
            head_reference_digest: [5; 32],
            index_digest: [2; 32],
            worktree_digest: [3; 32],
            source_content_digest: [6; 32],
            target_content_digest: [7; 32],
            policy_digest: Some([4; 32]),
            scope: GitComparisonScope::Unstaged,
        };
        let mut registry = SelectionRegistry::default();
        let token = registry
            .create(
                owner.clone(),
                view.clone(),
                SelectionPlan::new(b"a", b"b").unwrap(),
            )
            .unwrap();
        registry.sessions.get_mut(&token).unwrap().expires =
            Instant::now() - Duration::from_secs(1);
        assert_eq!(
            registry.preview(&token, &owner, &view, &[]),
            Err(SelectionSessionError::Unauthorized)
        );
        assert!(registry.sessions.is_empty());
    }
}
