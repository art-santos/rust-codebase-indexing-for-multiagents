use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GrepArgs {
    pub buffer: String,
    pub pattern: String,
    pub max_matches: usize,
    pub window: usize,
    pub ignore_case: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GrepMatch {
    pub file_path: String,
    pub line_number: usize,
    pub offset: usize,
    pub matched_text: String,
    pub snippet: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GrepCommandResponse {
    pub pattern: String,
    pub total_matches: usize,
    pub matches: Vec<GrepMatch>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MatchIndices { pub start: usize, pub end: usize }
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ContextMatch { pub pre_context: String, pub matched: String, pub post_context: String }

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareGrepConfigInput {
    pub identifier: String,
    pub pattern: String,
    pub max_matches: usize,
    pub window: usize,
    pub ignore_case: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareGrepConfigOutput {
    pub identifier: String,
    pub pattern: String,
    pub max_matches: usize,
    pub window: usize,
    pub ignore_case: bool,
}

#[derive(Debug, Clone)]
pub struct FormatGrepOutputInput {
    pub matches: Vec<crate::cli::output::GrepMatch>,
    pub pattern: String,
    pub format: crate::cli::output::OutputFormat,
}

#[derive(Debug, Clone)]
pub struct FormatGrepOutputResult {
    pub output_message: String,
}
