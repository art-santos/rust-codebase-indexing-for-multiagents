use super::{Embedder, Result};
use crate::error::CommandError;
use serde_json::json;
use futures::future::join_all;
use reqwest::Client;

/// Google API embedder for semantic search.
pub struct GoogleEmbedder {
    api_key: String,
    model: String,
    dimensions: usize,
    client: Client,
}

impl GoogleEmbedder {
    /// Creates a new Google embedder.
    pub fn new(api_key: String, model: &str, dimensions: usize) -> Self {
        Self {
            api_key,
            model: model.to_string(),
            dimensions,
            client: Client::new(),
        }
    }
}

#[async_trait::async_trait]
impl Embedder for GoogleEmbedder {
    fn dimensions(&self) -> usize {
        self.dimensions
    }

    fn model_name(&self) -> &'static str {
        "google/gemini-embedding-2" // Keep static for DB tracking
    }

    async fn embed(&self, text: &str) -> Result<Vec<f32>> {
        let batch_result = self.embed_batch(&[text]).await?;
        Ok(batch_result.into_iter().next().unwrap_or_default())
    }

    async fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        let chunks: Vec<_> = texts.chunks(100).collect();
        
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:batchEmbedContents?key={}",
            self.model, self.api_key
        );

        let futures = chunks.into_iter().map(|chunk_batch| {
            let requests: Vec<serde_json::Value> = chunk_batch
                .iter()
                .map(|text| {
                    let task_type = if text.starts_with("task: code_retrieval_query | query: ") {
                        "RETRIEVAL_QUERY"
                    } else {
                        "RETRIEVAL_DOCUMENT"
                    };

                    json!({
                        "model": format!("models/{}", self.model),
                        "content": {
                            "parts": [{"text": text}]
                        },
                        "taskType": task_type,
                        "outputDimensionality": self.dimensions
                    })
                })
                .collect();

            let payload = json!({
                "requests": requests
            });

            self.client.post(&url)
                .json(&payload)
                .send()
        });

        let responses = join_all(futures).await;
        let mut all_embeddings = Vec::with_capacity(texts.len());

        for res_result in responses {
            let res = res_result.map_err(|e| {
                crate::Error::Command(CommandError::ExecutionFailed(format!(
                    "Google API Request Failed: {}", e
                )))
            })?;

            let status = res.status();
            if !status.is_success() {
                let err_body = res.text().await.unwrap_or_default();
                let redacted_url = url.split("?key=").next().unwrap_or(&url);
                return Err(crate::Error::Command(CommandError::ExecutionFailed(format!(
                    "Google API Error: HTTP {} at URL: {}\nResponse Body: {}", status, redacted_url, err_body
                ))));
            }

            let json_res: serde_json::Value = res.json().await.map_err(|e| {
                crate::Error::Command(CommandError::ExecutionFailed(format!(
                    "Failed to parse Google API response: {}", e
                )))
            })?;

            if let Some(embeddings) = json_res.get("embeddings").and_then(|e| e.as_array()) {
                for emb in embeddings {
                    if let Some(values) = emb.get("values").and_then(|v| v.as_array()) {
                        let vec: Vec<f32> = values
                            .iter()
                            .filter_map(|v| v.as_f64().map(|f| f as f32))
                            .collect();
                        all_embeddings.push(vec);
                    }
                }
            } else {
                return Err(crate::Error::Command(CommandError::ExecutionFailed(
                    "Google API response did not contain 'embeddings' array".to_string()
                )));
            }
        }

        Ok(all_embeddings)
    }
}
