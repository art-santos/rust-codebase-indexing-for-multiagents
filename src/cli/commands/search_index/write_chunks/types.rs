use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WriteChunksArgs {
    pub buffer: String,
    pub out_dir: PathBuf,
    pub chunk_size: usize,
    pub overlap: usize,
    pub prefix: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WriteChunksResult {
    pub status: String,
    pub chunks_written: usize,
    pub output_directory: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareWriteChunksConfigInput {
    pub identifier: String,
    pub out_dir: PathBuf,
    pub chunk_size: usize,
    pub overlap: usize,
    pub prefix: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareWriteChunksConfigOutput {
    pub identifier: String,
    pub out_dir: PathBuf,
    pub chunk_size: usize,
    pub overlap: usize,
    pub prefix: String,
}

#[derive(Debug, Clone)]
pub struct FormatWriteChunksOutputInput {
    pub paths: Vec<String>,
    pub format: crate::cli::output::OutputFormat,
}

#[derive(Debug, Clone)]
pub struct FormatWriteChunksOutputResult {
    pub output_message: String,
}
pub type RawText = String;
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BufferMetadata { pub id: i64, pub name: String, pub size: usize }
