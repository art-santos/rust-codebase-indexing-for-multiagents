use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DeleteBufferArgs {
    pub buffer: String,
    pub yes: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DeleteBufferResponse {
    pub success: bool,
    pub buffer_id: i64,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareDeleteBufferConfigInput {
    pub identifier: String,
    pub yes: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareDeleteBufferConfigOutput {
    pub identifier: String,
    pub yes: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatDeleteBufferOutputInput {
    pub buffer_name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatDeleteBufferOutputResult {
    pub output_message: String,
}
