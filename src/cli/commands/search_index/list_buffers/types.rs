use serde::{Deserialize, Serialize};
use crate::core::Buffer;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ListBuffersArgs {}

#[derive(Debug, Serialize, Deserialize)]
pub struct ListBuffersResponse {
    pub buffers: Vec<Buffer>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareListBuffersConfigInput {}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareListBuffersConfigOutput {}

#[derive(Debug, Clone)]
pub struct FormatListBuffersOutputInput {
    pub buffers: Vec<Buffer>,
    pub format: crate::cli::output::OutputFormat,
}

#[derive(Debug, Clone)]
pub struct FormatListBuffersOutputResult {
    pub output_message: String,
}
pub type RawText = String;
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BufferMetadata { pub id: i64, pub name: String, pub size: usize }
