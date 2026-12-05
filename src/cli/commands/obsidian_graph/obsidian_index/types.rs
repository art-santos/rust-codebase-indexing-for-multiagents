use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ObsidianIndexArgs {
    pub vault_path: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ObsidianIndexResult {
    pub nodes_created: usize,
    pub edges_created: usize,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareObsidianIndexConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareObsidianIndexConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatObsidianIndexOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatObsidianIndexOutputResult {
    pub output_message: String,
}
