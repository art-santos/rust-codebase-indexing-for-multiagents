use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChunkStatusArgs {}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChunkStatusResponse {
    pub total_chunks: usize,
    pub embedded_chunks: usize,
    pub pending_chunks: usize,
    pub orphaned_chunks: usize,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareChunkStatusConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareChunkStatusConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatChunkStatusOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatChunkStatusOutputResult {
    pub output_message: String,
}
