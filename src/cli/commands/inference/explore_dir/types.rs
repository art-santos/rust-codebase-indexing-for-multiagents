use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ExploreDirArgs {
    pub dir: PathBuf,
    pub ignore: String,
    pub extensions: String,
    pub model: String,
    pub system_prompt: Option<String>,
    pub prompt_prefix: Option<String>,
    pub prompt_suffix: Option<String>,
    pub temperature: Option<f32>,
    pub top_p: Option<f32>,
    pub top_k_model: Option<u32>,
    pub thinking: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FileExplorationResult {
    pub file: String,
    pub explanation: String,
    pub usage: TokenUsage,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TokenUsage {
    pub prompt_tokens: i64,
    pub candidates_tokens: i64,
    pub total_tokens: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FileBatch { pub batch_id: usize, pub files: Vec<std::path::PathBuf> }
// Pipeline: ExploreDirArgs -> Vec<FileBatch> -> Vec<PromptString> -> Vec<FileExplorationResult>


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareExploreDirConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareExploreDirConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatExploreDirOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatExploreDirOutputResult {
    pub output_message: String,
}
