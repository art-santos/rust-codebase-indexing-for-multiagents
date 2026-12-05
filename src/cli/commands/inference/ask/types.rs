use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AskArgs {
    pub query: String,
    pub top_k: usize,
    pub max_chunks_per_file: usize,
    pub threshold: f32,
    pub mode: String,
    pub rrf_k: u32,
    pub buffer: Option<String>,
    pub model: String,
    pub system_prompt: Option<String>,
    pub prompt_prefix: Option<String>,
    pub prompt_suffix: Option<String>,
    pub temperature: Option<f32>,
    pub top_p: Option<f32>,
    pub top_k_model: Option<u32>,
    pub thinking: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AskResponse {
    pub query: String,
    pub answer: String,
    pub cached: bool,
    pub cache_type: Option<String>,
    pub usage: TokenUsage,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TokenUsage {
    pub prompt_tokens: i64,
    pub candidates_tokens: i64,
    pub total_tokens: i64,
}

pub type PromptString = String;
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LlmUsage { pub prompt_tokens: u32, pub completion_tokens: u32, pub total_tokens: u32 }
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LlmResponse { pub text: String, pub usage: Option<LlmUsage> }
// Pipeline: AskArgs -> HydratedChunk -> PromptString -> LlmResponse


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareAskConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareAskConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatAskOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatAskOutputResult {
    pub output_message: String,
}
