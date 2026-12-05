use serde::{Deserialize, Serialize};
use crate::search::SearchResult;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SearchArgs {
    pub query: String,
    pub top_k: usize,
    pub max_chunks_per_file: usize,
    pub threshold: f32,
    pub mode: String,
    pub rrf_k: u32,
    pub buffer: Option<String>,
    pub preview: bool,
    pub preview_len: usize,
    pub paths_only: bool,
    pub explore_ast: bool,
    pub explore_depth: usize,
    pub explore_raw: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchCommandResponse {
    pub pattern: String,
    pub total_matches: usize,
    pub matches: Vec<SearchResult>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScoredChunk { pub chunk: crate::core::Chunk, pub score: f32 }
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HydratedChunk { pub chunk: crate::core::Chunk, pub content: String, pub score: f32 }

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareSearchConfigInput {
    pub query: String,
    pub top_k: usize,
    pub max_chunks_per_file: usize,
    pub threshold: f32,
    pub mode: String,
    pub rrf_k: u32,
    pub buffer: Option<String>,
    pub preview: bool,
    pub preview_len: usize,
    pub paths_only: bool,
    pub explore_ast: bool,
    pub explore_depth: usize,
    pub explore_raw: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareSearchConfigOutput {
    pub query: String,
    pub top_k: usize,
    pub max_chunks_per_file: usize,
    pub threshold: f32,
    pub mode: String,
    pub rrf_k: u32,
    pub buffer: Option<String>,
    pub preview: bool,
    pub preview_len: usize,
    pub paths_only: bool,
    pub explore_ast: bool,
    pub explore_depth: usize,
    pub explore_raw: bool,
}

#[derive(Debug, Clone)]
pub struct FormatSearchOutputInput {
    pub results: Vec<SearchResult>,
    pub query: String,
    pub mode: String,
    pub format: crate::cli::output::OutputFormat,
    pub top_k: usize,
    pub max_chunks_per_file: usize,
    pub paths_only: bool,
}

#[derive(Debug, Clone)]
pub struct FormatSearchOutputResult {
    pub output_message: String,
}
pub type Vector = Vec<f32>;
pub type Tokens = Vec<String>;
