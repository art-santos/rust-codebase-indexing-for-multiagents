use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PeekArgs {
    pub buffer: String,
    pub start: usize,
    pub end: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PeekResponse {
    pub start_line: usize,
    pub end_line: usize,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreparePeekConfigInput {
    pub identifier: String,
    pub start: usize,
    pub end: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreparePeekConfigOutput {
    pub identifier: String,
    pub start: usize,
    pub end: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatPeekOutputInput {
    pub content: String,
    pub start: usize,
    pub end: usize,
    pub format: crate::cli::output::OutputFormat,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatPeekOutputResult {
    pub output_message: String,
}
