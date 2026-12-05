use serde::{Deserialize, Serialize};
use crate::core::Chunk;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChunkListArgs {
    pub buffer: String,
    pub preview: bool,
    pub preview_len: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChunkListResponse {
    pub buffer_id: i64,
    pub total_chunks: usize,
    pub chunks: Vec<Chunk>,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareChunkListConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareChunkListConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatChunkListOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatChunkListOutputResult {
    pub output_message: String,
}
