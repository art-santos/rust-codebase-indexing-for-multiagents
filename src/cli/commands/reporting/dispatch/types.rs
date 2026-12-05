use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DispatchArgs {
    pub buffer: String,
    pub batch_size: usize,
    pub workers: Option<usize>,
    pub query: Option<String>,
    pub mode: String,
    pub threshold: f32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChunkReference {
    pub chunk_id: i64,
    pub buffer_id: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DispatchBatch {
    pub batch_id: usize,
    pub chunks: Vec<ChunkReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DispatchResponse {
    pub total_batches: usize,
    pub batches: Vec<DispatchBatch>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Batch { pub id: usize, pub chunks: Vec<crate::core::Chunk> }
// Pipeline: DispatchArgs -> Vec<Chunk> -> Vec<Batch> -> Vec<DispatchBatch>


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareDispatchConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareDispatchConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatDispatchOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatDispatchOutputResult {
    pub output_message: String,
}
