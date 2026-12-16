//! Deterministic local commit-message simulation. No provider or execution API.
use crate::{
    core::{
        error::{AppError, ErrorCode},
        workspace::{Workspace, WorkspaceError, WorkspaceId, WorkspaceRegistry, WorkspaceTrust},
    },
    security::{paths::PathError, redaction::redact_text},
    services::git::{GitErrorCode, GitRequest, GitResponse, GitService},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    io::{ErrorKind, Read},
    path::{Component, Path},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use uuid::Uuid;
const CONTEXT_LIMIT: usize = 256 * 1024;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(transparent)]
pub struct ContextId(Uuid);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextState {
    Preview,
    Generating,
    Ready,
    Stale,
    Cancelled,
    Failed,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextPreview {
    pub id: ContextId,
    pub diff_digest: String,
    pub files: Vec<String>,
    pub text: String,
    pub prompt: String,
    pub prompt_trusted: bool,
    pub state: ContextState,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    pub context_id: ContextId,
    pub diff_digest: String,
    pub title: String,
    pub body: String,
    pub summary: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AiError {
    Unauthorized,
    Untrusted,
    InvalidInput,
    EmptyContext,
    Conflict,
    Cancelled,
    LimitExceeded,
    ToolFailed,
    CleanupFailed,
    Internal,
}
impl From<AiError> for AppError {
    fn from(error: AiError) -> Self {
        let (code, message) = match error {
            AiError::Unauthorized => (
                ErrorCode::Unauthorized,
                "O contexto não pertence a este workspace e janela.",
            ),
            AiError::Untrusted => (
                ErrorCode::Untrusted,
                "Confie no workspace antes de preparar contexto Git.",
            ),
            AiError::InvalidInput => (
                ErrorCode::InvalidInput,
                "Configuração de commit inválida ou não suportada nesta simulação.",
            ),
            AiError::EmptyContext => (
                ErrorCode::InvalidInput,
                "Não há alterações selecionadas elegíveis para a sugestão.",
            ),
            AiError::Conflict => (
                ErrorCode::Conflict,
                "O diff ou as regras mudaram; prepare e revise um novo contexto.",
            ),
            AiError::Cancelled => (
                ErrorCode::Cancelled,
                "Sugestão cancelada. Nenhum commit foi executado.",
            ),
            AiError::LimitExceeded => (
                ErrorCode::LimitExceeded,
                "O contexto excedeu os limites da simulação.",
            ),
            AiError::ToolFailed => (
                ErrorCode::ToolFailed,
                "Não foi possível ler o contexto Git selecionado.",
            ),
            AiError::CleanupFailed => (
                ErrorCode::CleanupFailed,
                "Não foi possível confirmar o encerramento da leitura de contexto.",
            ),
            AiError::Internal => (
                ErrorCode::Internal,
                "O estado da sugestão está indisponível.",
            ),
        };
        AppError::new(code, message, false)
    }
}
impl std::fmt::Display for AiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&AppError::from(*self).message)
    }
}
impl std::error::Error for AiError {}
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CommitRules {
    enabled: Option<bool>,
    language: Option<String>,
    #[serde(rename = "provider")]
    _provider: Option<String>,
    #[serde(rename = "model")]
    _model: Option<String>,
    format: Option<String>,
    max_subject_length: Option<usize>,
    include_description: Option<bool>,
    include_emoji: Option<bool>,
    prompt_file: Option<String>,
    diff_scope: Option<String>,
    #[serde(default)]
    exclude_paths: Vec<String>,
    #[serde(default)]
    subject_prefix: String,
}
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GitRules {
    ai_commit: Option<CommitRules>,
}
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProjectSettings {
    schema_version: u32,
    #[serde(default)]
    git: GitRules,
}
struct Prepared {
    digest: String,
    files: Vec<String>,
    text: String,
    prompt: String,
    rules: CommitRules,
    policy_digest: String,
}
struct Entry {
    window: String,
    workspace: WorkspaceId,
    preview: ContextPreview,
    policy_digest: String,
}
#[derive(Default)]
pub struct AiMockService {
    entries: Mutex<HashMap<ContextId, Entry>>,
}
impl AiMockService {
    pub fn preview(
        &self,
        git: &GitService,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace: WorkspaceId,
        cancel: &AtomicBool,
    ) -> Result<ContextPreview, AiError> {
        let prepared = prepare(git, workspaces, window, workspace, cancel)?;
        let id = ContextId(Uuid::new_v4());
        let preview = ContextPreview {
            id,
            diff_digest: prepared.digest,
            files: prepared.files,
            text: prepared.text,
            prompt_trusted: !prepared.prompt.is_empty(),
            prompt: prepared.prompt,
            state: ContextState::Preview,
        };
        if serde_json::to_vec(&preview)
            .map_err(|_| AiError::Internal)?
            .len()
            > crate::core::operation::CONTROL_MESSAGE_LIMIT
        {
            return Err(AiError::LimitExceeded);
        }
        let mut entries = self.entries.lock().map_err(|_| AiError::Internal)?;
        if entries
            .values()
            .filter(|entry| entry.workspace == workspace)
            .count()
            >= 4
        {
            return Err(AiError::LimitExceeded);
        }
        // Recheck authorization under the insertion lock, matching teardown ordering.
        authorized(workspaces, window, workspace)?;
        entries.insert(
            id,
            Entry {
                window: window.into(),
                workspace,
                preview: preview.clone(),
                policy_digest: prepared.policy_digest,
            },
        );
        Ok(preview)
    }
    pub fn state(
        &self,
        window: &str,
        workspace: WorkspaceId,
        id: ContextId,
    ) -> Result<ContextState, AiError> {
        let entries = self.entries.lock().map_err(|_| AiError::Internal)?;
        Ok(owned(&entries, window, workspace, id)?.preview.state)
    }
    pub fn discard(
        &self,
        window: &str,
        workspace: WorkspaceId,
        id: ContextId,
    ) -> Result<(), AiError> {
        let mut entries = self.entries.lock().map_err(|_| AiError::Internal)?;
        owned(&entries, window, workspace, id)?;
        entries.remove(&id);
        Ok(())
    }
    pub fn forget_workspace(&self, workspace: WorkspaceId) -> Result<(), AiError> {
        self.entries
            .lock()
            .map_err(|_| AiError::Internal)?
            .retain(|_, entry| entry.workspace != workspace);
        Ok(())
    }
    pub fn generate(
        &self,
        git: &GitService,
        workspaces: &WorkspaceRegistry,
        window: &str,
        workspace: WorkspaceId,
        id: ContextId,
        cancel: &AtomicBool,
    ) -> Result<Suggestion, AiError> {
        let (digest, policy_digest) = {
            let mut entries = self.entries.lock().map_err(|_| AiError::Internal)?;
            let entry = entries
                .get_mut(&id)
                .filter(|e| e.window == window && e.workspace == workspace)
                .ok_or(AiError::Unauthorized)?;
            if !matches!(
                entry.preview.state,
                ContextState::Preview | ContextState::Ready
            ) {
                return Err(AiError::Conflict);
            }
            entry.preview.state = ContextState::Generating;
            (
                entry.preview.diff_digest.clone(),
                entry.policy_digest.clone(),
            )
        };
        let result = (|| {
            let fresh = prepare(git, workspaces, window, workspace, cancel)?;
            if fresh.digest != digest || fresh.policy_digest != policy_digest {
                return Err(AiError::Conflict);
            }
            if cancel.load(Ordering::Acquire) {
                return Err(AiError::Cancelled);
            }
            let english = fresh.rules.language.as_deref() == Some("en");
            let summary = if english {
                format!("Update {} selected file(s)", fresh.files.len())
            } else {
                format!("Atualiza {} arquivo(s) selecionado(s)", fresh.files.len())
            };
            let format = fresh.rules.format.as_deref().unwrap_or("{summary}");
            let title = format
                .replace("[{ticket}] ", "")
                .replace("{ticket}", "")
                .replace("{summary}", &summary);
            if title.contains(['{', '}', '\n', '\r', '\0']) {
                return Err(AiError::InvalidInput);
            }
            let title = format!(
                "{}{}{}",
                if fresh.rules.include_emoji == Some(true) {
                    "🔧 "
                } else {
                    ""
                },
                fresh.rules.subject_prefix,
                title
            );
            let title = redact_text(&title)
                .chars()
                .take(fresh.rules.max_subject_length.unwrap_or(72))
                .collect();
            let body = if fresh.rules.include_description.unwrap_or(true) {
                fresh
                    .files
                    .iter()
                    .map(|path| format!("- {}", path.replace('\n', "\\n").replace('\r', "\\r")))
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                String::new()
            };
            if body.len() > 8192 {
                return Err(AiError::LimitExceeded);
            }
            Ok(Suggestion {
                context_id: id,
                diff_digest: digest,
                title,
                body,
                summary,
            })
        })();
        let mut entries = self.entries.lock().map_err(|_| AiError::Internal)?;
        let entry = entries
            .get_mut(&id)
            .filter(|e| e.window == window && e.workspace == workspace)
            .ok_or(AiError::Unauthorized)?;
        entry.preview.state = match &result {
            Ok(_) => ContextState::Ready,
            Err(AiError::Conflict) => ContextState::Stale,
            Err(AiError::Cancelled) => ContextState::Cancelled,
            Err(_) => ContextState::Failed,
        };
        result
    }
}
fn owned<'a>(
    entries: &'a HashMap<ContextId, Entry>,
    window: &str,
    workspace: WorkspaceId,
    id: ContextId,
) -> Result<&'a Entry, AiError> {
    entries
        .get(&id)
        .filter(|e| e.window == window && e.workspace == workspace)
        .ok_or(AiError::Unauthorized)
}
fn authorized(
    workspaces: &WorkspaceRegistry,
    window: &str,
    id: WorkspaceId,
) -> Result<Workspace, AiError> {
    let workspace = workspaces
        .get(window, id)
        .map_err(|_| AiError::Unauthorized)?;
    if workspace.trust() != WorkspaceTrust::Trusted {
        return Err(AiError::Untrusted);
    }
    Ok(workspace)
}
fn read_optional(
    workspace: &Workspace,
    path: &str,
    limit: usize,
) -> Result<Option<String>, AiError> {
    let file = match workspace.open_file(Path::new(path)) {
        Ok(file) => file,
        Err(WorkspaceError::Path(PathError::Io(ErrorKind::NotFound))) => return Ok(None),
        Err(_) => return Err(AiError::InvalidInput),
    };
    let mut bytes = Vec::new();
    file.take((limit + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| AiError::ToolFailed)?;
    if bytes.len() > limit {
        return Err(AiError::LimitExceeded);
    }
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| AiError::InvalidInput)
}
fn prepare(
    git: &GitService,
    workspaces: &WorkspaceRegistry,
    window: &str,
    id: WorkspaceId,
    cancel: &AtomicBool,
) -> Result<Prepared, AiError> {
    if cancel.load(Ordering::Acquire) {
        return Err(AiError::Cancelled);
    }
    let workspace = authorized(workspaces, window, id)?;
    let settings_text =
        read_optional(&workspace, ".arp/settings.json", 16 * 1024)?.unwrap_or_default();
    let rules = if settings_text.is_empty() {
        CommitRules::default()
    } else {
        let settings: ProjectSettings =
            serde_json::from_str(&settings_text).map_err(|_| AiError::InvalidInput)?;
        if settings.schema_version != 1 {
            return Err(AiError::InvalidInput);
        }
        settings.git.ai_commit.unwrap_or_default()
    };
    validate_rules(&rules)?;
    let prompt = read_optional(&workspace, ".arp/prompts/commit.md", 8192)?.unwrap_or_default();
    let policy_digest = digest(format!("{settings_text}\0{prompt}").as_bytes());
    let snapshot = git
        .execute(
            workspaces,
            window,
            id,
            GitRequest::StagedSnapshot {},
            cancel,
        )
        .map_err(|error| match error.code {
            GitErrorCode::Cancelled => AiError::Cancelled,
            GitErrorCode::LimitExceeded => AiError::LimitExceeded,
            GitErrorCode::CleanupFailed => AiError::CleanupFailed,
            GitErrorCode::Unauthorized => AiError::Unauthorized,
            GitErrorCode::Untrusted => AiError::Untrusted,
            _ => AiError::ToolFailed,
        })?;
    let GitResponse::StagedSnapshot { files: staged } = snapshot else {
        return Err(AiError::Internal);
    };
    let diff_digest = digest(&serde_json::to_vec(&staged).map_err(|_| AiError::Internal)?);
    let mut files = Vec::new();
    let mut text = String::new();
    for file in staged {
        if sensitive_path(&file.path, &rules.exclude_paths) {
            continue;
        }
        let patch = redact_text(&file.patch);
        if text.len() + patch.len() > CONTEXT_LIMIT {
            return Err(AiError::LimitExceeded);
        }
        files.push(file.path);
        text.push_str(&patch);
    }
    if files.is_empty() {
        return Err(AiError::EmptyContext);
    }
    if cancel.load(Ordering::Acquire) {
        return Err(AiError::Cancelled);
    }
    Ok(Prepared {
        digest: diff_digest,
        files,
        text,
        prompt: redact_text(&prompt),
        rules,
        policy_digest,
    })
}
fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn sensitive_path(path: &str, excludes: &[String]) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.split('/').any(|part| {
        matches!(
            part,
            ".arp"
                | ".ssh"
                | ".aws"
                | ".gnupg"
                | ".kube"
                | ".npmrc"
                | ".pypirc"
                | ".netrc"
                | ".htpasswd"
                | "auth.json"
        ) || part.starts_with(".env")
            || part == ".git"
            || part.contains("credential")
            || part.contains("secret")
            || part == "id_rsa"
            || part == "id_ed25519"
            || part.ends_with(".pem")
            || part.ends_with(".key")
            || part.ends_with(".p12")
            || part.ends_with(".pfx")
    }) || excludes.iter().any(|rule| {
        path == rule.trim_end_matches('/')
            || path.starts_with(&format!("{}/", rule.trim_end_matches('/')))
    })
}
fn validate_rules(rules: &CommitRules) -> Result<(), AiError> {
    if rules.enabled == Some(false)
        || rules.diff_scope.as_deref().is_some_and(|s| s != "staged")
        || rules
            .language
            .as_deref()
            .is_some_and(|s| !matches!(s, "pt-BR" | "en"))
        || rules
            .max_subject_length
            .is_some_and(|n| !(16..=120).contains(&n))
        || rules
            .prompt_file
            .as_deref()
            .is_some_and(|s| s != ".arp/prompts/commit.md")
        || rules.subject_prefix.len() > 64
        || rules.subject_prefix.contains(['\0', '\r', '\n'])
        || rules.exclude_paths.len() > 64
        || rules.exclude_paths.iter().any(|rule| {
            rule.is_empty()
                || rule.len() > 1024
                || rule.contains('\0')
                || Path::new(rule)
                    .components()
                    .any(|c| !matches!(c, Component::Normal(_)))
        })
    {
        return Err(AiError::InvalidInput);
    }
    Ok(())
}
