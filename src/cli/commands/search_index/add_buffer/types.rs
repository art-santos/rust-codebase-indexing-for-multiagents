use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AddBufferArgs {
    pub name: String,
    pub content: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AddBufferResponse {
    pub buffer_id: i64,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareAddBufferConfigInput {
    pub name: String,
    pub content: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareAddBufferConfigOutput {
    pub name: String,
    pub content: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatAddBufferOutputInput {
    pub name: String,
    pub buffer_id: i64,
    pub size: usize,
    pub format: crate::cli::output::OutputFormat,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatAddBufferOutputResult {
    pub output_message: String,
}
pub type RawText = String;
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BufferMetadata { pub id: i64, pub name: String, pub size: usize }
