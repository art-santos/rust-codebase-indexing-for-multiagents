use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ObsidianQueryArgs {
    pub sql: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ObsidianQueryResponse {
    pub query: String,
    pub row_count: usize,
    pub rows: Vec<serde_json::Value>,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareObsidianQueryConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareObsidianQueryConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatObsidianQueryOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatObsidianQueryOutputResult {
    pub output_message: String,
}
