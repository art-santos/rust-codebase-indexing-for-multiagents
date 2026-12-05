//! Qwen3-Reranker-8B Cloud Reranker client implementation.

use crate::Result;
use serde::Deserialize;
use std::collections::HashMap;

/// Reranker client using hosted Qwen3-Reranker-8B via Ollama Cloud.
pub struct QwenReranker {
    api_key: String,
    base_url: String,
    model_name: String,
    client: reqwest::Client,
}

impl QwenReranker {
    /// Creates a new QwenReranker.
    pub fn new(api_key: String, base_url: String, model_name: String) -> Self {
        let client = reqwest::Client::new();
        Self {
            api_key,
            base_url,
            model_name,
            client,
        }
    }

    /// Reranks candidate chunks against a query.
    /// Returns a sorted list of chunk IDs and their new scores.
    pub async fn rerank(&self, query: &str, candidates: &[(i64, String)]) -> Result<Vec<(i64, f64)>> {
        if candidates.is_empty() {
            return Ok(Vec::new());
        }

        // We construct the /v1/completions endpoint URL by replacing /api with /v1
        let completions_url = if self.base_url.ends_with("/api") {
            let base = &self.base_url[..self.base_url.len() - 4];
            format!("{}/v1/completions", base)
        } else if self.base_url.ends_with("/api/") {
            let base = &self.base_url[..self.base_url.len() - 5];
            format!("{}/v1/completions", base)
        } else if self.base_url.contains("/api") {
            self.base_url.replace("/api", "/v1/completions")
        } else {
            format!("{}/v1/completions", self.base_url)
        };

        let mut scored_candidates = Vec::with_capacity(candidates.len());

        for (id, content) in candidates {
            // Build the Qwen3 Cross-Encoder Prompt Template
            let prompt = format!(
                "<|im_start|>system\nJudge whether the Document meets the requirements based on the Query and the Instruct provided. Note that the answer can only be \"yes\" or \"no\".<|im_end|>\n<|im_start|>user\n<Instruct>: Given a web search query, retrieve relevant passages that answer the query\n<Query>: {}\n<Document>: {}<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n",
                query, content
            );

            let payload = serde_json::json!({
                "model": self.model_name,
                "prompt": prompt,
                "max_tokens": 1,
                "temperature": 0.0,
                "logprobs": 5
            });

            let mut req = self.client.post(&completions_url).json(&payload);

            let is_localhost = self.base_url.contains("localhost") || self.base_url.contains("127.0.0.1");
            if !self.api_key.is_empty() && !is_localhost {
                req = req.header("Authorization", format!("Bearer {}", self.api_key));
            }

            let resp = req.send().await.map_err(|e| crate::error::Error::Config {
                message: format!("Reranker HTTP request failed: {e}"),
            })?;

            let mut score = 0.0;

            if resp.status().is_success() {
                if let Ok(body) = resp.json::<CompletionResponse>().await {
                    if let Some(choice) = body.choices.first() {
                        if let Some(ref logprobs_data) = choice.logprobs {
                            if let Some(ref top_logprobs_vec) = logprobs_data.top_logprobs {
                                if let Some(first_top) = top_logprobs_vec.first() {
                                    // Extract log probabilities for "yes" and "no" tokens
                                    let mut yes_logprob = None;
                                    let mut no_logprob = None;
                                    for (token, lp) in &first_top.tokens {
                                        let t_lower = token.to_lowercase();
                                        if t_lower == "yes" || t_lower == "y" {
                                            yes_logprob = Some(*lp);
                                        } else if t_lower == "no" || t_lower == "n" {
                                            no_logprob = Some(*lp);
                                        }
                                    }

                                    match (yes_logprob, no_logprob) {
                                        (Some(y_lp), Some(n_lp)) => {
                                            // Softmax to get probability
                                            let y_val = y_lp.exp();
                                            let n_val = n_lp.exp();
                                            if (y_val + n_val) > 0.0 {
                                                score = y_val / (y_val + n_val);
                                            }
                                        }
                                        (Some(y_lp), None) => {
                                            score = y_lp.exp();
                                        }
                                        _ => {
                                            // Fallback to text matching
                                            let text_lower = choice.text.trim().to_lowercase();
                                            if text_lower == "yes" || text_lower.starts_with('y') {
                                                score = 1.0;
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            // Fallback to text matching if logprobs are not enabled
                            let text_lower = choice.text.trim().to_lowercase();
                            if text_lower == "yes" || text_lower.starts_with('y') {
                                score = 1.0;
                            }
                        }
                    }
                }
            } else {
                // If /v1/completions fails or isn't supported, fall back to /api/generate
                let native_generate_url = if self.base_url.ends_with('/') {
                    format!("{}generate", self.base_url)
                } else {
                    format!("{}/generate", self.base_url)
                };

                let native_payload = serde_json::json!({
                    "model": self.model_name,
                    "prompt": prompt,
                    "stream": false,
                    "options": {
                        "num_predict": 1,
                        "temperature": 0.0
                    }
                });

                let mut native_req = self.client.post(&native_generate_url).json(&native_payload);
                let is_localhost = self.base_url.contains("localhost") || self.base_url.contains("127.0.0.1");
                if !self.api_key.is_empty() && !is_localhost {
                    native_req = native_req.header("Authorization", format!("Bearer {}", self.api_key));
                }

                if let Ok(native_resp) = native_req.send().await {
                    if native_resp.status().is_success() {
                        #[derive(Deserialize)]
                        struct NativeGenerateResponse {
                            response: String,
                        }
                        if let Ok(native_body) = native_resp.json::<NativeGenerateResponse>().await {
                            let text_lower = native_body.response.trim().to_lowercase();
                            if text_lower == "yes" || text_lower.starts_with('y') {
                                score = 1.0;
                            }
                        }
                    }
                }
            }

            scored_candidates.push((*id, score));
        }

        // Sort candidates descending by score
        scored_candidates.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        Ok(scored_candidates)
    }
}

#[derive(Deserialize, Debug)]
struct TopLogprob {
    #[serde(flatten)]
    tokens: HashMap<String, f64>,
}

#[derive(Deserialize, Debug)]
struct Logprobs {
    top_logprobs: Option<Vec<TopLogprob>>,
}

#[derive(Deserialize, Debug)]
struct Choice {
    text: String,
    logprobs: Option<Logprobs>,
}

#[derive(Deserialize, Debug)]
struct CompletionResponse {
    choices: Vec<Choice>,
}
