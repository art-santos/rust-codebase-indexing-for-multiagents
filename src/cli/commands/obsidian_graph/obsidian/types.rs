use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ObsidianRouterConfig {
    pub default_vault_path: String,
    pub is_initialized: bool,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareObsidianConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareObsidianConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatObsidianOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatObsidianOutputResult {
    pub output_message: String,
}
