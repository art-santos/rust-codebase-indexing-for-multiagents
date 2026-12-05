use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RebuildWorkspaceArgs {
    pub dirs: Vec<PathBuf>,
    pub ignore: String,
    pub extensions: String,
    pub force: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkspaceRebuildResult {
    pub success: bool,
    pub files_indexed: usize,
    pub chunks_embedded: usize,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareRebuildWorkspaceConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareRebuildWorkspaceConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatRebuildWorkspaceOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatRebuildWorkspaceOutputResult {
    pub output_message: String,
}
