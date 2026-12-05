use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UpdateBufferArgs {
    pub buffer: String,
    pub content: Option<String>,
    pub embed: bool,
    pub strategy: String,
    pub chunk_size: usize,
    pub overlap: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateBufferResponse {
    pub buffer_id: i64,
    pub chunks_dropped: usize,
    pub chunks_created: usize,
    pub embeddings_updated: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChunkDiff { pub added: Vec<crate::core::Chunk>, pub removed_ids: Vec<i64> }

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareUpdateBufferConfigInput {
    pub identifier: String,
    pub content: Option<String>,
    pub embed: bool,
    pub strategy: String,
    pub chunk_size: usize,
    pub overlap: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareUpdateBufferConfigOutput {
    pub identifier: String,
    pub content: Option<String>,
    pub embed: bool,
    pub strategy: String,
    pub chunk_size: usize,
    pub overlap: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatUpdateBufferOutputInput {
    pub buffer_name: String,
    pub content_size: usize,
    pub old_chunk_count: usize,
    pub new_chunk_count: usize,
    pub strategy: String,
    pub embed_count: Option<(usize, String)>,
    pub format: crate::cli::output::OutputFormat,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatUpdateBufferOutputResult {
    pub output_message: String,
}
pub type RawText = String;
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BufferMetadata { pub id: i64, pub name: String, pub size: usize }
