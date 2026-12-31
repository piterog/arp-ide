//! AI tools installed in the user's account (ADR 021).
//! The WebView chooses a provider id and a model name, never a path, command or argument.
use super::session::{read_record, write_record};
use crate::core::{
    error::{AppError, ErrorCode},
    operation::terminate_process_group,
    workspace::{WorkspaceId, WorkspaceRegistry},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[cfg(not(feature = "us5-desktop-fixture"))]
use std::os::unix::fs::MetadataExt;
use std::{
    fs,
    io::{Read, Write},
    os::unix::{fs::DirBuilderExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
use uuid::Uuid;
#[cfg(feature = "us5-desktop-fixture")]
pub mod desktop_fixture;
mod validation;
pub use validation::{CaptureBudget, Fingerprint, ToolBlockedReason, ToolPolicy, ToolRecord};
mod identity;
#[cfg(test)]
pub(crate) use identity::tests::PrivateFixture;
pub use identity::{
    PreparationFailure, PreparedTool, ValidatedTool, prepare_tool, run_internal_capture_worker,
};

const FILE: &str = "ai.json";
const TIMEOUT: Duration = validation::GENERATION_TIMEOUT;
const VERSION_TIMEOUT: Duration = validation::VERSION_TIMEOUT;
const OUTPUT_LIMIT: usize = 256 * 1024;
const POLL: Duration = Duration::from_millis(20);
/// Every Codex 0.174 feature that adds a shell, browser, app, plugin, hook or agent capability.
/// `codex debug prompt-input` with these flags lists no command tool (T012).
const CODEX_DISABLED: [&str; 24] = [
    "shell_tool",
    "unified_exec",
    "shell_snapshot",
    "hooks",
    "apps",
    "plugins",
    "remote_plugin",
    "browser_use",
    "browser_use_external",
    "browser_use_full_cdp_access",
    "in_app_browser",
    "in_app_local_automation",
    "computer_use",
    "code_mode_host",
    "image_generation",
    "view_image",
    "multi_agent",
    "goals",
    "sleep_tool",
    "tool_suggest",
    "skill_mcp_dependency_install",
    "workspace_dependencies",
    "daemon_auto_start",
    "daemon_updates",
];
const SCHEMA: &str = r#"{"type":"object","properties":{"summary":{"type":"string"},"body":{"type":"string"}},"required":["summary","body"],"additionalProperties":false}"#;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AiProvider {
    #[default]
    None,
    Claude,
    Codex,
}

impl AiProvider {
    #[cfg(not(feature = "us5-desktop-fixture"))]
    fn program(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Claude => Some("claude"),
            Self::Codex => Some("codex"),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::None => "Nenhuma ferramenta",
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AiSettings {
    pub provider: AiProvider,
    pub model: String,
}

impl AiSettings {
    pub(crate) fn validate(&self) -> Result<(), AppError> {
        // The model follows `--model` as its own argument; it must never look like an option.
        if self.model.len() > 64
            || self
                .model
                .bytes()
                .next()
                .is_some_and(|byte| !byte.is_ascii_alphanumeric())
            || !self
                .model
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._:-".contains(&byte))
        {
            return Err(AppError::new(
                ErrorCode::InvalidInput,
                "O modelo aceita até 64 letras, números, ponto, hífen, sublinhado ou dois-pontos.",
                false,
            ));
        }
        Ok(())
    }
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Preferences {
    version: u8,
    ai: AiSettings,
}

/// Internal migration check for the existing workspace-scoped store.
/// It does not authorize access before opening a workspace or expose IPC.
#[derive(Debug, PartialEq, Eq)]
pub enum AiInitialState {
    Pending,
    Complete(AiSettings),
}

pub fn initial_state(
    state_dir: &Path,
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
) -> Result<AiInitialState, AppError> {
    let identity = workspaces.recovery_identity(window, workspace_id)?;
    let state = match read_record::<Preferences>(state_dir, identity, FILE)? {
        Some(preferences) if preferences.version == 1 => {
            preferences.ai.validate()?;
            AiInitialState::Complete(preferences.ai)
        }
        Some(_) => return Err(AppError::invalid_input()),
        None => AiInitialState::Pending,
    };
    workspaces.get(window, workspace_id)?;
    Ok(state)
}

pub fn read(
    state_dir: &Path,
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
) -> Result<AiSettings, AppError> {
    match initial_state(state_dir, workspaces, window, workspace_id)? {
        AiInitialState::Pending => Ok(AiSettings::default()),
        AiInitialState::Complete(settings) => Ok(settings),
    }
}

pub fn write(
    state_dir: &Path,
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
    settings: &AiSettings,
) -> Result<(), AppError> {
    let identity = workspaces.recovery_identity(window, workspace_id)?;
    settings.validate()?;
    write_record(
        state_dir,
        identity,
        FILE,
        &Preferences {
            version: 1,
            ai: settings.clone(),
        },
    )
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolStatus {
    pub provider: AiProvider,
    pub available: bool,
    pub version: Option<String>,
    pub validated: bool,
    pub blocked_reason: Option<ToolBlockedReason>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiToolsStatus {
    pub settings: AiSettings,
    pub tools: Vec<ToolStatus>,
}

pub fn status(settings: AiSettings) -> AiToolsStatus {
    let tools = [AiProvider::Claude, AiProvider::Codex]
        .into_iter()
        .map(|provider| {
            let program = locate(provider);
            candidate_status(provider, program.as_deref(), &ToolPolicy::current())
        })
        .collect();
    AiToolsStatus { settings, tools }
}

/// Finds the tool by its fixed name in the account `PATH` and in `~/.local/bin`.
#[cfg(feature = "us5-desktop-fixture")]
pub fn locate(provider: AiProvider) -> Option<PathBuf> {
    desktop_fixture::source(provider)
}

#[cfg(not(feature = "us5-desktop-fixture"))]
pub fn locate(provider: AiProvider) -> Option<PathBuf> {
    let name = provider.program()?;
    let path = std::env::var_os("PATH").unwrap_or_default();
    let local = std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/bin"));
    std::env::split_paths(&path)
        .chain(local)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(name))
        .find(|candidate| trusted_executable(candidate))
}

#[cfg(not(feature = "us5-desktop-fixture"))]
fn trusted_executable(path: &Path) -> bool {
    let user = rustix::process::geteuid().as_raw();
    fs::metadata(path).is_ok_and(|metadata| {
        metadata.is_file()
            && metadata.mode() & 0o111 != 0
            && metadata.mode() & 0o022 == 0
            && (metadata.uid() == user || metadata.uid() == 0)
    })
}

fn candidate_status(
    provider: AiProvider,
    program: Option<&Path>,
    policy: &ToolPolicy,
) -> ToolStatus {
    ToolStatus {
        provider,
        available: program.is_some(),
        version: None,
        validated: false,
        blocked_reason: Some(if program.is_none() {
            ToolBlockedReason::Missing
        } else if !policy.has_provider(provider) {
            ToolBlockedReason::NotValidated
        } else {
            ToolBlockedReason::NotPrepared
        }),
    }
}

/// A tool resolved by the Rust side from the saved preferences.
#[cfg(test)]
#[derive(Clone, Debug)]
pub struct AiTool {
    pub provider: AiProvider,
    pub program: PathBuf,
    pub model: String,
}

#[cfg(test)]
impl AiTool {
    /// Resolves the saved choice; the WebView only confirms the provider and model it showed.
    pub fn resolve(settings: &AiSettings) -> Result<Self, AppError> {
        Self::resolve_program(settings, locate(settings.provider))
    }

    fn resolve_program(settings: &AiSettings, program: Option<PathBuf>) -> Result<Self, AppError> {
        if settings.provider == AiProvider::None {
            return Err(AppError::new(
                ErrorCode::InvalidInput,
                "Escolha uma ferramenta em Editar › Preferências de IA.",
                false,
            ));
        }
        program.ok_or_else(|| {
            AppError::new(
                ErrorCode::ToolMissing,
                format!(
                    "{} não foi encontrado nesta conta. Instale ou faça login pelo terminal.",
                    settings.provider.label()
                ),
                false,
            )
        })?;
        Err(AppError::new(
            ErrorCode::ToolFailed,
            "Geração indisponível: a versão e a identidade da ferramenta ainda não foram validadas.",
            false,
        ))
    }
}

/// The model's answer before the project format, prefix and limits are applied.
pub struct Draft {
    pub summary: String,
    pub body: String,
    pub usage: Option<String>,
}

#[cfg(test)]
pub fn draft(tool: &AiTool, prompt: &str, cancel: &AtomicBool) -> Result<Draft, AppError> {
    draft_command(
        tool.provider,
        &tool.model,
        Command::new(&tool.program),
        prompt,
        cancel,
        &tool.program,
        None,
    )
}

/// Typed path for G1 acquisition; there is no fallback to the original pathname.
pub fn draft_validated(
    tool: &ValidatedTool,
    prompt: &str,
    cancel: &AtomicBool,
) -> Result<Draft, AppError> {
    tool.ensure_current()?;
    let result = draft_command(
        tool.provider(),
        tool.model(),
        tool.command(),
        prompt,
        cancel,
        Path::new("IA"),
        Some(tool.cancel_flag()),
    );
    match result {
        Ok(draft) => {
            tool.ensure_policy_current()?;
            Ok(draft)
        }
        Err(error) => {
            if error.code == ErrorCode::CleanupFailed {
                tool.mark_failed_collection();
            }
            Err(error)
        }
    }
}

fn draft_command(
    provider: AiProvider,
    model: &str,
    mut command: Command,
    prompt: &str,
    cancel: &AtomicBool,
    program: &Path,
    extra_cancel: Option<&AtomicBool>,
) -> Result<Draft, AppError> {
    let scratch = Scratch::new()?;
    let result = (|| {
        let output_file = scratch.0.join("answer.json");
        command.current_dir(&scratch.0);
        match provider {
            AiProvider::Claude => {
                command.args([
                    "-p",
                    "--output-format",
                    "json",
                    "--json-schema",
                    SCHEMA,
                    "--tools",
                    "",
                    "--strict-mcp-config",
                    "--disable-slash-commands",
                    "--no-session-persistence",
                    // Hooks and plugins come from the account settings and run commands.
                    "--setting-sources",
                    "project",
                    "--settings",
                    r#"{"disableAllHooks":true}"#,
                ]);
                if !model.is_empty() {
                    command.args(["--model", model]);
                }
            }
            AiProvider::Codex => {
                let schema_file = scratch.0.join("schema.json");
                fs::write(&schema_file, SCHEMA).map_err(|_| AppError::internal())?;
                command
                    .args([
                        "exec",
                        "--sandbox",
                        "read-only",
                        "--skip-git-repo-check",
                        "--ephemeral",
                        "--ignore-rules",
                        "--ignore-user-config",
                        "--color",
                        "never",
                        "-c",
                        "web_search=\"disabled\"",
                        "-c",
                        "model_reasoning_effort=\"low\"",
                        "--output-schema",
                    ])
                    .arg(&schema_file)
                    .arg("-o")
                    .arg(&output_file);
                for feature in CODEX_DISABLED {
                    command.arg("--disable").arg(feature);
                }
                if !model.is_empty() {
                    command.args(["-m", model]);
                }
                command.arg("-");
            }
            AiProvider::None => return Err(AppError::invalid_input()),
        }
        let output = run_releasing(
            command,
            Some(prompt.as_bytes().to_vec()),
            TIMEOUT,
            cancel,
            program,
            None,
            extra_cancel,
        )?;
        let label = provider.label();
        if !output.success {
            return Err(tool_failure(label, &output));
        }
        let (answer, usage) = match provider {
            AiProvider::Claude => {
                let envelope: Value =
                    serde_json::from_slice(&output.stdout).map_err(|_| invalid_answer(label))?;
                if envelope["is_error"] == Value::Bool(true) {
                    let detail = envelope["result"].as_str().unwrap_or_default();
                    return Err(AppError::new(
                        ErrorCode::ToolFailed,
                        format!("{label} recusou a solicitação: {}", excerpt(detail)),
                        true,
                    ));
                }
                let answer = match &envelope["structured_output"] {
                    Value::Object(_) => envelope["structured_output"].clone(),
                    _ => parse_answer(envelope["result"].as_str().unwrap_or_default())
                        .ok_or_else(|| invalid_answer(label))?,
                };
                // Cached prompt tokens are reported apart from `input_tokens` and still count.
                let usage = &envelope["usage"];
                let input = [
                    "input_tokens",
                    "cache_creation_input_tokens",
                    "cache_read_input_tokens",
                ]
                .iter()
                .filter_map(|key| usage[key].as_u64())
                .sum::<u64>();
                let usage = usage["output_tokens"]
                    .as_u64()
                    .filter(|_| input > 0)
                    .map(|output| format!("{input} tokens de entrada, {output} de saída"));
                (answer, usage)
            }
            AiProvider::Codex => {
                let text = fs::read_to_string(&output_file).map_err(|_| invalid_answer(label))?;
                // `codex exec` prints the total after "tokens used", with locale digit grouping.
                let stderr = String::from_utf8_lossy(&output.stderr);
                let usage = stderr
                    .lines()
                    .skip_while(|line| line.trim() != "tokens used")
                    .nth(1)
                    .map(|line| {
                        line.chars()
                            .filter(char::is_ascii_digit)
                            .collect::<String>()
                    })
                    .filter(|digits| !digits.is_empty() && digits.len() < 12)
                    .map(|digits| format!("{digits} tokens no total"));
                (
                    parse_answer(&text).ok_or_else(|| invalid_answer(label))?,
                    usage,
                )
            }
            AiProvider::None => return Err(AppError::invalid_input()),
        };
        let field = |name: &str| {
            answer[name]
                .as_str()
                .map(|text| {
                    text.chars()
                        .filter(|c| *c == '\n' || !c.is_control())
                        .collect::<String>()
                })
                .ok_or_else(|| invalid_answer(label))
        };
        let summary = field("summary")?
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let body = field("body")?.trim().to_owned();
        if summary.is_empty() || summary.chars().count() > 200 || body.len() > 8192 {
            return Err(invalid_answer(label));
        }
        Ok(Draft {
            summary,
            body,
            usage,
        })
    })();
    if result
        .as_ref()
        .is_err_and(|error: &AppError| error.code == ErrorCode::CleanupFailed)
    {
        scratch.preserve();
    } else {
        scratch.finish()?;
    }
    result
}

fn parse_answer(text: &str) -> Option<Value> {
    let text = text.trim();
    let text = text
        .strip_prefix("```json")
        .or_else(|| text.strip_prefix("```"))
        .and_then(|rest| rest.strip_suffix("```"))
        .unwrap_or(text);
    serde_json::from_str::<Value>(text.trim())
        .ok()
        .filter(Value::is_object)
}

fn invalid_answer(label: &str) -> AppError {
    AppError::new(
        ErrorCode::ToolFailed,
        format!("{label} respondeu fora do formato esperado. Gere novamente."),
        true,
    )
}

fn excerpt(text: &str) -> String {
    let clean: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let clean = clean.trim();
    let start = clean.chars().count().saturating_sub(500);
    clean.chars().skip(start).collect()
}

fn tool_failure(label: &str, output: &Output) -> AppError {
    let detail = if output.stderr.iter().any(|b| !b.is_ascii_whitespace()) {
        &output.stderr
    } else {
        &output.stdout
    };
    AppError::new(
        ErrorCode::ToolFailed,
        format!(
            "{label} terminou com erro. Confira o login e o modelo pelo terminal. {}",
            excerpt(&String::from_utf8_lossy(detail))
        ),
        true,
    )
}

/// Private empty working directory, removed after the call.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self, AppError> {
        let path = std::env::temp_dir().join(format!("arp-ai-{}", Uuid::new_v4()));
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&path)
            .map_err(|_| AppError::internal())?;
        Ok(Self(path))
    }
    fn finish(mut self) -> Result<(), AppError> {
        let path = std::mem::take(&mut self.0);
        fs::remove_dir_all(path).map_err(|_| {
            AppError::new(
                ErrorCode::CleanupFailed,
                "Não foi possível remover o diretório temporário privado de IA.",
                false,
            )
        })
    }
    fn preserve(mut self) {
        self.0.clear();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if !self.0.as_os_str().is_empty() && fs::remove_dir_all(&self.0).is_err() {
            eprintln!("CLEANUP_FAILED while disposing private AI working directory");
        }
    }
}

struct Output {
    success: bool,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

fn reader(
    mut pipe: impl Read + Send + 'static,
    exceeded: Arc<AtomicBool>,
) -> mpsc::Receiver<Result<Vec<u8>, ()>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let mut chunk = [0; 8192];
        let result = loop {
            match pipe.read(&mut chunk) {
                Ok(0) => break Ok(bytes),
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => break Err(()),
                Ok(length) if bytes.len() + length > OUTPUT_LIMIT => {
                    exceeded.store(true, Ordering::Release);
                    break Ok(bytes);
                }
                Ok(length) => bytes.extend_from_slice(&chunk[..length]),
            }
        };
        drop(pipe);
        let _ = sender.send(result);
    });
    receiver
}

fn collect_pipe<T>(
    receiver: Option<mpsc::Receiver<Result<T, ()>>>,
    message: &str,
) -> Result<T, AppError> {
    receiver
        .ok_or_else(|| {
            AppError::new(
                ErrorCode::CleanupFailed,
                "Canal da ferramenta de IA indisponível.",
                false,
            )
        })?
        .recv_timeout(Duration::from_secs(1))
        .map_err(|_| {
            AppError::new(
                ErrorCode::CleanupFailed,
                "Não foi possível confirmar a coleta dos canais de IA.",
                false,
            )
        })?
        .map_err(|_| AppError::new(ErrorCode::ToolFailed, message, false))
}

fn run(
    command: Command,
    input: Option<Vec<u8>>,
    timeout: Duration,
    cancel: &AtomicBool,
    program: &Path,
) -> Result<Output, AppError> {
    run_releasing(command, input, timeout, cancel, program, None, None)
}

fn run_releasing(
    mut command: Command,
    input: Option<Vec<u8>>,
    timeout: Duration,
    cancel: &AtomicBool,
    program: &Path,
    release_after_spawn: Option<fs::File>,
    extra_cancel: Option<&AtomicBool>,
) -> Result<Output, AppError> {
    if cancel.load(Ordering::Acquire)
        || extra_cancel.is_some_and(|flag| flag.load(Ordering::Acquire))
    {
        return Err(AppError::new(
            ErrorCode::Cancelled,
            "Preparação cancelada.",
            false,
        ));
    }
    command
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    let mut child = command.spawn().map_err(|_| {
        AppError::new(
            ErrorCode::ToolMissing,
            format!(
                "Não foi possível iniciar {}.",
                program.file_name().unwrap_or_default().to_string_lossy()
            ),
            false,
        )
    })?;
    // The capture worker waits for stdin before copying/sealing. Its inherited
    // writer must be the only remaining writable reference before ENABLE_VERITY.
    drop(release_after_spawn);
    let expects_input = input.is_some();
    let mut input_done = None;
    if let (Some(mut stdin), Some(input)) = (child.stdin.take(), input) {
        let (sender, receiver) = mpsc::channel();
        input_done = Some(receiver);
        thread::spawn(move || {
            let result = stdin.write_all(&input).map_err(|_| ());
            drop(stdin);
            let _ = sender.send(result);
        });
    }
    let exceeded = Arc::new(AtomicBool::new(false));
    let stdout = child
        .stdout
        .take()
        .map(|pipe| reader(pipe, Arc::clone(&exceeded)));
    let stderr = child
        .stderr
        .take()
        .map(|pipe| reader(pipe, Arc::clone(&exceeded)));
    let deadline = Instant::now() + timeout;
    let outcome = loop {
        if cancel.load(Ordering::Acquire)
            || extra_cancel.is_some_and(|flag| flag.load(Ordering::Acquire))
        {
            break Err(AppError::new(
                ErrorCode::Cancelled,
                "Geração cancelada. Nada foi enviado ao commit.",
                false,
            ));
        }
        if Instant::now() >= deadline {
            break Err(AppError::new(
                ErrorCode::ToolFailed,
                "A ferramenta de IA não respondeu no prazo. Tente um modelo mais leve.",
                true,
            ));
        }
        if exceeded.load(Ordering::Acquire) {
            break Err(AppError::new(
                ErrorCode::LimitExceeded,
                "A resposta da ferramenta de IA excedeu 256 KiB.",
                false,
            ));
        }
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) => thread::sleep(POLL),
            Err(_) => break Err(AppError::internal()),
        }
    };
    // Reap the whole group, including helpers the tool started in the background.
    terminate_process_group(&mut child).map_err(|_| {
        AppError::new(
            ErrorCode::CleanupFailed,
            "Não foi possível confirmar o encerramento da ferramenta de IA.",
            false,
        )
    })?;
    let stdout = collect_pipe(
        stdout,
        "Falha ao ler a resposta completa da ferramenta de IA.",
    );
    let stderr = collect_pipe(
        stderr,
        "Falha ao ler o diagnóstico completo da ferramenta de IA.",
    );
    let input = if expects_input {
        collect_pipe(input_done, "A ferramenta não recebeu o contexto completo.")
    } else {
        Ok(())
    };
    for error in [
        stdout.as_ref().err(),
        stderr.as_ref().err(),
        input.as_ref().err(),
    ]
    .into_iter()
    .flatten()
    {
        if error.code == ErrorCode::CleanupFailed {
            return Err(error.clone());
        }
    }
    let status = outcome?;
    if exceeded.load(Ordering::Acquire) {
        return Err(AppError::new(
            ErrorCode::LimitExceeded,
            "A resposta da ferramenta de IA excedeu 256 KiB.",
            false,
        ));
    }
    let stdout = stdout?;
    let stderr = stderr?;
    if status.success() {
        input?;
    }
    Ok(Output {
        success: status.success(),
        stdout,
        stderr,
    })
}

#[cfg(test)]
mod validation_gate_tests {
    use super::*;

    #[test]
    fn failed_pipe_read_cannot_be_accepted_as_a_valid_version_prefix() {
        struct BrokenPrefix(bool);
        impl Read for BrokenPrefix {
            fn read(&mut self, bytes: &mut [u8]) -> std::io::Result<usize> {
                if self.0 {
                    return Err(std::io::Error::other("injected read failure"));
                }
                self.0 = true;
                let prefix = b"codex-cli 1.2.3\n";
                bytes[..prefix.len()].copy_from_slice(prefix);
                Ok(prefix.len())
            }
        }
        let received = reader(BrokenPrefix(false), Arc::new(AtomicBool::new(false)))
            .recv_timeout(Duration::from_secs(2))
            .unwrap();
        assert!(
            received.is_err(),
            "a failed read delivered a success-looking prefix"
        );
    }

    #[test]
    fn successful_child_that_refuses_stdin_is_not_successful_context_delivery() {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", "exec 0<&-; printf ok"]);
        let result = run(
            command,
            Some(vec![b'x'; 2 * 1024 * 1024]),
            Duration::from_secs(3),
            &AtomicBool::new(false),
            Path::new("synthetic fixture"),
        );
        assert!(
            result.is_err(),
            "prompt delivery failure was silently ignored"
        );
    }

    #[test]
    fn status_never_executes_an_unqualified_candidate() {
        let root = std::env::temp_dir().join(format!("arp-ai-status-{}", Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let marker = root.join("executed");
        let program = root.join("codex");
        fs::write(
            &program,
            format!(
                "#!/bin/sh\ntouch '{}'\necho 'codex-cli 1.2.3'\n",
                marker.display()
            ),
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
        let status = candidate_status(AiProvider::Codex, Some(&program), &ToolPolicy::production());
        assert!(status.available);
        assert!(!status.validated);
        assert_eq!(status.version, None);
        assert_eq!(status.blocked_reason, Some(ToolBlockedReason::NotValidated));
        assert!(
            !marker.exists(),
            "status must not run --version before artifact approval"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn found_executable_is_rejected_before_generation_until_identity_is_validated() {
        for provider in [AiProvider::Claude, AiProvider::Codex] {
            let settings = AiSettings {
                provider,
                model: String::new(),
            };
            let error = AiTool::resolve_program(&settings, Some(PathBuf::from("/synthetic/tool")))
                .unwrap_err();
            assert_eq!(error.code, ErrorCode::ToolFailed);
            assert!(error.message.contains("identidade"));
            let error = AiTool::resolve_program(&settings, None).unwrap_err();
            assert_eq!(error.code, ErrorCode::ToolMissing);
        }
    }
}
