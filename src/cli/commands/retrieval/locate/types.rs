use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LocateArgs {
    pub pattern: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LocateMatch {
    pub path: String,
    pub buffer_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LocateResponse {
    pub pattern: String,
    pub matches: Vec<LocateMatch>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareLocateConfigInput {
    pub pattern: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareLocateConfigOutput {
    pub pattern: String,
}

#[derive(Debug, Clone)]
pub struct FormatLocateOutputInput {
    pub paths: Vec<String>,
    pub pattern: String,
    pub format: crate::cli::output::OutputFormat,
}

#[derive(Debug, Clone)]
pub struct FormatLocateOutputResult {
    pub output_message: String,
}
