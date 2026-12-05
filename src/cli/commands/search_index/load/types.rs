use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LoadArgs {
    pub file: PathBuf,
    pub name: Option<String>,
    pub chunker: String,
    pub chunk_size: usize,
    pub overlap: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoadResponse {
    pub buffer_id: i64,
    pub name: String,
    pub size_bytes: usize,
    pub chunks_created: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareLoadConfigInput {
    pub file_path: PathBuf,
    pub name: Option<String>,
    pub chunker_strategy: String,
    pub chunk_size: usize,
    pub overlap: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareLoadConfigOutput {
    pub file_path: PathBuf,
    pub name: Option<String>,
    pub chunker_strategy: String,
    pub chunk_size: usize,
    pub overlap: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatLoadOutputInput {
    pub files_processed: usize,
    pub name: Option<String>,
    pub total_chunks: usize,
    pub total_embedded: usize,
    pub file_path: PathBuf,
    pub format: crate::cli::output::OutputFormat,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatLoadOutputResult {
    pub output_message: String,
}
