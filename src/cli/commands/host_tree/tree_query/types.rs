use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TreeQueryArgs {
    pub sql: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TreeQueryResponse {
    pub query: String,
    pub row_count: usize,
    pub rows: Vec<serde_json::Value>,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareTreeQueryConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareTreeQueryConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatTreeQueryOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatTreeQueryOutputResult {
    pub output_message: String,
}
