use serde::{Deserialize, Serialize};
use crate::core::{Buffer, Chunk};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ShowBufferArgs {
    pub buffer: String,
    pub chunks: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ShowBufferResponse {
    pub buffer: Buffer,
    pub chunks: Option<Vec<Chunk>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareShowBufferConfigInput {
    pub identifier: String,
    pub chunks: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareShowBufferConfigOutput {
    pub identifier: String,
    pub chunks: bool,
}

#[derive(Debug, Clone)]
pub struct FormatShowBufferOutputInput {
    pub buffer: Buffer,
    pub chunks: Option<Vec<Chunk>>,
    pub format: crate::cli::output::OutputFormat,
}

#[derive(Debug, Clone)]
pub struct FormatShowBufferOutputResult {
    pub output_message: String,
}
