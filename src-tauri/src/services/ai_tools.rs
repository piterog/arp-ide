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
use std::{
    fs,
    io::{Read, Write},
    os::unix::{
        fs::{DirBuilderExt, MetadataExt},
        process::CommandExt,
    },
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

const FILE: &str = "ai.json";
const TIMEOUT: Duration = Duration::from_secs(120);
const VERSION_TIMEOUT: Duration = Duration::from_secs(5);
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
    fn validate(&self) -> Result<(), AppError> {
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

pub fn read(
    state_dir: &Path,
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
) -> Result<AiSettings, AppError> {
    let identity = workspaces.recovery_identity(window, workspace_id)?;
    let settings = match read_record::<Preferences>(state_dir, identity, FILE)? {
        Some(preferences) if preferences.version == 1 => preferences.ai,
        Some(_) => return Err(AppError::invalid_input()),
        None => AiSettings::default(),
    };
    settings.validate()?;
    workspaces.get(window, workspace_id)?;
    Ok(settings)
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
            ToolStatus {
                provider,
                available: program.is_some(),
                version: program.as_deref().and_then(version),
            }
        })
        .collect();
    AiToolsStatus { settings, tools }
}

/// Finds the tool by its fixed name in the account `PATH` and in `~/.local/bin`.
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

fn trusted_executable(path: &Path) -> bool {
    let user = rustix::process::geteuid().as_raw();
    fs::metadata(path).is_ok_and(|metadata| {
        metadata.is_file()
            && metadata.mode() & 0o111 != 0
            && metadata.mode() & 0o022 == 0
            && (metadata.uid() == user || metadata.uid() == 0)
    })
}

fn version(program: &Path) -> Option<String> {
    let mut command = Command::new(program);
    command.arg("--version");
    let output = run(
        command,
        None,
        VERSION_TIMEOUT,
        &AtomicBool::new(false),
        program,
    )
    .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text.lines().next()?.trim();
    (output.success && !line.is_empty())
        .then(|| line.chars().filter(|c| !c.is_control()).take(80).collect())
}

/// A tool resolved by the Rust side from the saved preferences.
#[derive(Clone, Debug)]
pub struct AiTool {
    pub provider: AiProvider,
    pub program: PathBuf,
    pub model: String,
}

impl AiTool {
    /// Resolves the saved choice; the WebView only confirms the provider and model it showed.
    pub fn resolve(settings: &AiSettings) -> Result<Self, AppError> {
        if settings.provider == AiProvider::None {
            return Err(AppError::new(
                ErrorCode::InvalidInput,
                "Escolha uma ferramenta em Editar › Preferências de IA.",
                false,
            ));
        }
        let program = locate(settings.provider).ok_or_else(|| {
            AppError::new(
                ErrorCode::ToolMissing,
                format!(
                    "{} não foi encontrado nesta conta. Instale ou faça login pelo terminal.",
                    settings.provider.label()
                ),
                false,
            )
        })?;
        Ok(Self {
            provider: settings.provider,
            program,
            model: settings.model.clone(),
        })
    }
}

/// The model's answer before the project format, prefix and limits are applied.
pub struct Draft {
    pub summary: String,
    pub body: String,
    pub usage: Option<String>,
}

pub fn draft(tool: &AiTool, prompt: &str, cancel: &AtomicBool) -> Result<Draft, AppError> {
    let scratch = Scratch::new()?;
    let output_file = scratch.0.join("answer.json");
    let mut command = Command::new(&tool.program);
    command.current_dir(&scratch.0);
    match tool.provider {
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
            if !tool.model.is_empty() {
                command.args(["--model", &tool.model]);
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
            if !tool.model.is_empty() {
                command.args(["-m", &tool.model]);
            }
            command.arg("-");
        }
        AiProvider::None => return Err(AppError::invalid_input()),
    }
    let output = run(
        command,
        Some(prompt.as_bytes().to_vec()),
        TIMEOUT,
        cancel,
        &tool.program,
    )?;
    let label = tool.provider.label();
    if !output.success {
        return Err(tool_failure(label, &output));
    }
    let (answer, usage) = match tool.provider {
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
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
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
) -> mpsc::Receiver<Vec<u8>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let mut chunk = [0; 8192];
        loop {
            match pipe.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(length) if bytes.len() + length > OUTPUT_LIMIT => {
                    exceeded.store(true, Ordering::Release);
                    break;
                }
                Ok(length) => bytes.extend_from_slice(&chunk[..length]),
            }
        }
        let _ = sender.send(bytes);
    });
    receiver
}

fn run(
    mut command: Command,
    input: Option<Vec<u8>>,
    timeout: Duration,
    cancel: &AtomicBool,
    program: &Path,
) -> Result<Output, AppError> {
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
    if let (Some(mut stdin), Some(input)) = (child.stdin.take(), input) {
        thread::spawn(move || {
            let _ = stdin.write_all(&input);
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
        if cancel.load(Ordering::Acquire) {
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
    let collect = |receiver: Option<mpsc::Receiver<Vec<u8>>>| {
        receiver
            .and_then(|receiver| receiver.recv_timeout(Duration::from_secs(1)).ok())
            .unwrap_or_default()
    };
    let (stdout, stderr) = (collect(stdout), collect(stderr));
    let status = outcome?;
    if exceeded.load(Ordering::Acquire) {
        return Err(AppError::new(
            ErrorCode::LimitExceeded,
            "A resposta da ferramenta de IA excedeu 256 KiB.",
            false,
        ));
    }
    Ok(Output {
        success: status.success(),
        stdout,
        stderr,
    })
}
