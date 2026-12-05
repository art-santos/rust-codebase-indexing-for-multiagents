use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChunkEmbedArgs {
    pub buffer: String,
    pub force: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChunkEmbedResult {
    pub buffer_id: Option<i64>,
    pub chunks_processed: usize,
    pub chunks_failed: usize,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareChunkEmbedConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareChunkEmbedConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatChunkEmbedOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatChunkEmbedOutputResult {
    pub output_message: String,
}
