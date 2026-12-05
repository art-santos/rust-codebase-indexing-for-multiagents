//! Ollama Cloud embedding generator implementation.

use crate::Result;
use crate::embedding::Embedder;
use serde::Deserialize;

/// Embedder implementation using Ollama Cloud API.
pub struct OllamaEmbedder {
    api_key: String,
    base_url: String,
    model_name: String,
    dimensions: usize,
    client: reqwest::Client,
}

impl OllamaEmbedder {
    /// Creates a new OllamaEmbedder.
    pub fn new(api_key: String, base_url: String, model_name: String, dimensions: usize) -> Self {
        let client = reqwest::Client::new();
        Self {
            api_key,
            base_url,
            model_name,
            dimensions,
            client,
        }
    }
}

#[derive(Deserialize)]
struct OllamaEmbedResponse {
    embeddings: Vec<Vec<f32>>,
}

#[async_trait::async_trait]
impl Embedder for OllamaEmbedder {
    fn dimensions(&self) -> usize {
        self.dimensions
    }

    fn model_name(&self) -> &'static str {
        "qwen3-embedding"
    }

    async fn embed(&self, text: &str) -> Result<Vec<f32>> {
        let embeddings = self.embed_batch(&[text]).await?;
        if let Some(emb) = embeddings.into_iter().next() {
            Ok(emb)
        } else {
            Err(crate::error::Error::Config {
                message: "Ollama Cloud returned empty embeddings".to_string(),
            })
        }
    }

    async fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        let url = if self.base_url.ends_with('/') {
            format!("{}embed", self.base_url)
        } else {
            format!("{}/embed", self.base_url)
        };

        let payload = serde_json::json!({
            "model": self.model_name,
            "input": texts,
            "options": {
                "num_ctx": 32768
            }
        });

        let mut req = self.client.post(&url).json(&payload);

        let is_localhost = self.base_url.contains("localhost") || self.base_url.contains("127.0.0.1");
        if !self.api_key.is_empty() && !is_localhost {
            req = req.header("Authorization", format!("Bearer {}", self.api_key));
        }

        let resp = req.send().await.map_err(|e| crate::error::Error::Config {
            message: format!("Ollama Cloud HTTP request failed: {e}"),
        })?;

        if !resp.status().is_success() {
            let status = resp.status();
            let error_text = resp.text().await.unwrap_or_default();
            return Err(crate::error::Error::Config {
                message: format!("Ollama Cloud returned error {status}: {error_text}"),
            });
        }

        let body: OllamaEmbedResponse = resp.json().await.map_err(|e| crate::error::Error::Config {
            message: format!("Failed to parse Ollama Cloud response: {e}"),
        })?;

        // Slice/Truncate each embedding to self.dimensions (Matryoshka representation truncation)
        let truncated: Vec<Vec<f32>> = body
            .embeddings
            .into_iter()
            .map(|mut emb| {
                if emb.len() > self.dimensions {
                    emb.truncate(self.dimensions);
                }
                emb
            })
            .collect();

        Ok(truncated)
    }
}
