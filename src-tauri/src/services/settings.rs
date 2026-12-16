//! Editor preferences belong to the user and never contain project metadata.
use super::session::{read_record, write_record};
use crate::core::{
    error::AppError,
    workspace::{WorkspaceId, WorkspaceRegistry},
};
use serde::{Deserialize, Serialize};
use std::path::Path;

const FILE: &str = "editor.json";

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EditorSettings {
    pub font_family: String,
    pub font_size: u8,
    pub tab_size: u8,
    pub insert_spaces: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Preferences {
    version: u8,
    editor: EditorSettings,
}

impl EditorSettings {
    fn validate(&self) -> Result<(), AppError> {
        if !matches!(
            self.font_family.as_str(),
            "monospace" | "Adwaita Mono" | "Source Code Pro" | "Liberation Mono"
        ) || !matches!(self.font_size, 11..=16 | 18 | 20 | 22 | 24)
            || !matches!(self.tab_size, 2 | 4 | 8)
        {
            return Err(AppError::invalid_input());
        }
        Ok(())
    }
}

pub fn read(
    state_dir: &Path,
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
) -> Result<Option<EditorSettings>, AppError> {
    let identity = workspaces.recovery_identity(window, workspace_id)?;
    let Some(settings) = read_record::<Preferences>(state_dir, identity, FILE)? else {
        return Ok(None);
    };
    if settings.version != 1 {
        return Err(AppError::invalid_input());
    }
    settings.editor.validate()?;
    workspaces.get(window, workspace_id)?;
    Ok(Some(settings.editor))
}

pub fn write(
    state_dir: &Path,
    workspaces: &WorkspaceRegistry,
    window: &str,
    workspace_id: WorkspaceId,
    settings: &EditorSettings,
) -> Result<(), AppError> {
    let identity = workspaces.recovery_identity(window, workspace_id)?;
    settings.validate()?;
    write_record(
        state_dir,
        identity,
        FILE,
        &Preferences {
            version: 1,
            editor: settings.clone(),
        },
    )
}
