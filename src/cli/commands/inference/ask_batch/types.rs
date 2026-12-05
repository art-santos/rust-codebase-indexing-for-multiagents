use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AskBatchArgs {
    pub top_k: usize,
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

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BatchQueryResult {
    pub query: String,
    pub answer: String,
    pub usage: TokenUsage,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TokenUsage {
    pub prompt_tokens: i64,
    pub candidates_tokens: i64,
    pub total_tokens: i64,
}

pub type QueryString = String;
// Pipeline: AskBatchArgs -> Vec<QueryString> -> Vec<LlmResponse>


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareAskBatchConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareAskBatchConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatAskBatchOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatAskBatchOutputResult {
    pub output_message: String,
}
