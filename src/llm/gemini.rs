//! Google Gemini LLM provider implementation.

use crate::error::{CommandError, Result};
use super::{LlmConfig, LlmProvider, LlmResponse};
use reqwest::Client;

/// Google Gemini client for generative text capabilities.
pub struct GeminiClient {
    api_key: String,
    model: String,
    client: Client,
}

impl GeminiClient {
    /// Creates a new Gemini client instance.
    #[must_use]
    pub fn new(api_key: String, model: &str) -> Self {
        Self {
            api_key,
            model: model.to_string(),
            client: Client::new(),
        }
    }
}

#[async_trait::async_trait]
impl LlmProvider for GeminiClient {
    async fn generate_content(
        &self,
        prompt: &str,
        system_instruction: &str,
        config: &LlmConfig,
    ) -> Result<LlmResponse> {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.model, self.api_key
        );

        let mut generation_config = serde_json::json!({});
        if let Some(t) = config.temperature {
            generation_config["temperature"] = serde_json::json!(t);
        }
        if let Some(p) = config.top_p {
            generation_config["topP"] = serde_json::json!(p);
        }
        if let Some(k) = config.top_k {
            generation_config["topK"] = serde_json::json!(k);
        }
        if config.thinking {
            generation_config["thinkingConfig"] = serde_json::json!({
                "thinkingBudgetTokens": 1024
            });
        }

        let payload = serde_json::json!({
            "contents": [{
                "parts": [{
                    "text": prompt
                }]
            }],
            "systemInstruction": {
                "parts": [{
                    "text": system_instruction
                }]
            },
            "generationConfig": generation_config
        });

        let res = self.client.post(&url)
            .json(&payload)
            .send()
            .await
            .map_err(|e| crate::Error::Command(CommandError::ExecutionFailed(format!(
                "Google API request failed: {}", e
            ))))?;

        let status = res.status();
        if !status.is_success() {
            let err_body = res.text().await.unwrap_or_default();
            return Err(crate::Error::Command(CommandError::ExecutionFailed(format!(
                "Google API Error: HTTP {}\nResponse: {}", status, err_body
            ))));
        }

        let json_res: serde_json::Value = res.json().await.map_err(|e| {
            crate::Error::Command(CommandError::ExecutionFailed(format!(
                "Failed to parse Google API response JSON: {}", e
            )))
        })?;

        let response_text = json_res
            .get("candidates")
            .and_then(|c| c.as_array())
            .and_then(|c| c.first())
            .and_then(|c| c.get("content"))
            .and_then(|c| c.get("parts"))
            .and_then(|p| p.as_array())
            .and_then(|p| p.first())
            .and_then(|p| p.get("text"))
            .and_then(|t| t.as_str());

        if let Some(text) = response_text {
            let prompt_tokens = json_res.get("usageMetadata").and_then(|u| u.get("promptTokenCount")).and_then(|t| t.as_i64()).unwrap_or(0);
            let candidate_tokens = json_res.get("usageMetadata").and_then(|u| u.get("candidatesTokenCount")).and_then(|t| t.as_i64()).unwrap_or(0);
            let total_tokens = json_res.get("usageMetadata").and_then(|u| u.get("totalTokenCount")).and_then(|t| t.as_i64()).unwrap_or(0);

            Ok(LlmResponse {
                text: text.to_string(),
                prompt_tokens,
                candidate_tokens,
                total_tokens,
            })
        } else {
            Err(crate::Error::Command(CommandError::ExecutionFailed(format!(
                "Unexpected response layout from Gemini API: {:?}", json_res
            ))))
        }
    }
}
