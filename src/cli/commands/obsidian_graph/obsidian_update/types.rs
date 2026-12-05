use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ObsidianUpdateArgs {
    pub vault_path: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ObsidianUpdateResult {
    pub nodes_updated: usize,
    pub edges_updated: usize,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareObsidianUpdateConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareObsidianUpdateConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatObsidianUpdateOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatObsidianUpdateOutputResult {
    pub output_message: String,
}
