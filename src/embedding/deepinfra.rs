//! DeepInfra Cloud embedding generator implementation.

use crate::Result;
use crate::embedding::Embedder;
use serde::Deserialize;

/// Embedder implementation using DeepInfra Cloud API.
pub struct DeepInfraEmbedder {
    api_key: String,
    base_url: String,
    model_name: String,
    dimensions: usize,
    client: reqwest::Client,
}

impl DeepInfraEmbedder {
    /// Creates a new DeepInfraEmbedder.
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
struct DeepInfraData {
    embedding: Vec<f32>,
}

#[derive(Deserialize)]
struct DeepInfraEmbedResponse {
    data: Vec<DeepInfraData>,
}

#[async_trait::async_trait]
impl Embedder for DeepInfraEmbedder {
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
                message: "DeepInfra returned empty embeddings".to_string(),
            })
        }
    }

    async fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        let payload = serde_json::json!({
            "model": self.model_name,
            "input": texts,
            "encoding_format": "float"
        });

        let mut req = self.client.post(&self.base_url).json(&payload);

        if !self.api_key.is_empty() {
            req = req.header("Authorization", format!("Bearer {}", self.api_key));
        }

        let resp = req.send().await.map_err(|e| crate::error::Error::Config {
            message: format!("DeepInfra Cloud HTTP request failed: {e}"),
        })?;

        if !resp.status().is_success() {
            let status = resp.status();
            let error_text = resp.text().await.unwrap_or_default();
            return Err(crate::error::Error::Config {
                message: format!("DeepInfra Cloud returned error {status}: {error_text}"),
            });
        }

        let body: DeepInfraEmbedResponse = resp.json().await.map_err(|e| crate::error::Error::Config {
            message: format!("Failed to parse DeepInfra Cloud response as JSON: {e}"),
        })?;

        // Slice/Truncate each embedding to self.dimensions (Matryoshka representation truncation)
        let truncated: Vec<Vec<f32>> = body.data.into_iter()
            .map(|d| {
                let mut emb = d.embedding;
                if emb.len() > self.dimensions {
                    emb.truncate(self.dimensions);
                }
                emb
            })
            .collect();

        Ok(truncated)
    }
}
