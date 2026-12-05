use serde::{Deserialize, Serialize};
use crate::core::Chunk;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChunkGetArgs {
    pub id: i64,
    pub metadata: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChunkGetResponse {
    pub chunk: Chunk,
    pub has_embedding: bool,
    pub ast_tags: Option<Vec<String>>,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareChunkGetConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareChunkGetConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatChunkGetOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatChunkGetOutputResult {
    pub output_message: String,
}
