use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChunkIndicesArgs {
    pub buffer: String,
    pub chunk_size: usize,
    pub overlap: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChunkBoundary {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChunkIndicesResponse {
    pub total_chunks: usize,
    pub boundaries: Vec<ChunkBoundary>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareChunkIndicesConfigInput {
    pub identifier: String,
    pub chunk_size: usize,
    pub overlap: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareChunkIndicesConfigOutput {
    pub identifier: String,
    pub chunk_size: usize,
    pub overlap: usize,
}

#[derive(Debug, Clone)]
pub struct FormatChunkIndicesOutputInput {
    pub indices: Vec<(usize, usize)>,
    pub format: crate::cli::output::OutputFormat,
}

#[derive(Debug, Clone)]
pub struct FormatChunkIndicesOutputResult {
    pub output_message: String,
}
pub type RawText = String;
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BufferMetadata { pub id: i64, pub name: String, pub size: usize }
