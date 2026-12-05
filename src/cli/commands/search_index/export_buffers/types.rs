use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use crate::core::Buffer;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ExportBuffersArgs {
    pub output: Option<PathBuf>,
    pub pretty: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExportBuffersResponse {
    pub total_exported: usize,
    pub file_path: Option<String>,
    pub buffers: Vec<Buffer>,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareExportBuffersConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareExportBuffersConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatExportBuffersOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatExportBuffersOutputResult {
    pub output_message: String,
}
