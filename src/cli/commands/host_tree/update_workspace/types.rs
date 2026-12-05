use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UpdateWorkspaceArgs {
    pub dirs: Vec<PathBuf>,
    pub ignore: String,
    pub extensions: String,
    pub embed: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkspaceUpdateResult {
    pub files_scanned: usize,
    pub files_added: usize,
    pub files_updated: usize,
    pub files_deleted: usize,
    pub embedded: bool,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareUpdateWorkspaceConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareUpdateWorkspaceConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatUpdateWorkspaceOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatUpdateWorkspaceOutputResult {
    pub output_message: String,
}
