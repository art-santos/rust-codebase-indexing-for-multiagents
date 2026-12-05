use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct EphemeralQueryResponse {
    pub rows: Vec<serde_json::Value>,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareQueryConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareQueryConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatQueryOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatQueryOutputResult {
    pub output_message: String,
}
