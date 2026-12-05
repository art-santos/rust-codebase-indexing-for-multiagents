use crate::error::{CommandError, Result, Error};
use crate::cli::commands::inference::ask::types::TokenUsage;

pub fn parse_gemini_response(json_res: &serde_json::Value) -> Result<(String, TokenUsage)> {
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
        let candidates_tokens = json_res.get("usageMetadata").and_then(|u| u.get("candidatesTokenCount")).and_then(|t| t.as_i64()).unwrap_or(0);
        let total_tokens = json_res.get("usageMetadata").and_then(|u| u.get("totalTokenCount")).and_then(|t| t.as_i64()).unwrap_or(0);

        Ok((text.to_string(), TokenUsage {
            prompt_tokens,
            candidates_tokens,
            total_tokens,
        }))
    } else {
        Err(Error::Command(CommandError::ExecutionFailed(format!(
            "Unexpected response layout from Gemini API: {:?}", json_res
        ))))
    }
}
