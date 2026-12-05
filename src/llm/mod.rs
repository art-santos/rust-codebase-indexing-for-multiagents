//! LLM Client Abstraction Layer.

use crate::error::Result;

/// Google Gemini LLM provider implementation.
pub mod gemini;

/// Configuration for generative AI requests.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LlmConfig {
    /// Randomness factor.
    pub temperature: Option<f32>,
    /// Nucleus sampling probability threshold.
    pub top_p: Option<f32>,
    /// Number of top tokens to consider.
    pub top_k: Option<u32>,
    /// Whether reasoning/thinking budget is enabled.
    pub thinking: bool,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            temperature: None,
            top_p: None,
            top_k: None,
            thinking: false,
        }
    }
}

/// Abstract representation of a returned LLM generation.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LlmResponse {
    /// Raw generated markdown text.
    pub text: String,
    /// Number of input context tokens.
    pub prompt_tokens: i64,
    /// Number of output generated tokens.
    pub candidate_tokens: i64,
    /// Combined total token count.
    pub total_tokens: i64,
}

/// Trait implemented by LLM providers (e.g. Gemini, Claude).
#[async_trait::async_trait]
pub trait LlmProvider: Send + Sync {
    /// Generates content for a given prompt, configuration, and system instruction.
    async fn generate_content(
        &self,
        prompt: &str,
        system_instruction: &str,
        config: &LlmConfig,
    ) -> Result<LlmResponse>;
}
