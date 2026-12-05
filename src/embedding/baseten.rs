//! Baseten Cloud embedding generator implementation.

use crate::Result;
use crate::embedding::Embedder;

/// Embedder implementation using Baseten Cloud API.
pub struct BasetenEmbedder {
    api_key: String,
    base_url: String,
    model_name: String,
    dimensions: usize,
    client: reqwest::Client,
}

impl BasetenEmbedder {
    /// Creates a new BasetenEmbedder.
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

fn extract_embeddings(val: &serde_json::Value) -> Option<Vec<Vec<f32>>> {
    if let Some(obj) = val.as_object() {
        // Handle OpenAI / Baseten {"data": [{"embedding": [...]}]} format
        if let Some(data_val) = obj.get("data") {
            if let Some(arr) = data_val.as_array() {
                let mut outer = Vec::new();
                let mut success = true;
                for item in arr {
                    if let Some(item_obj) = item.as_object() {
                        if let Some(emb_val) = item_obj.get("embedding") {
                            if let Some(emb_arr) = emb_val.as_array() {
                                let mut inner = Vec::new();
                                for f_val in emb_arr {
                                    if let Some(f) = f_val.as_f64() {
                                        inner.push(f as f32);
                                    } else {
                                        success = false;
                                        break;
                                    }
                                }
                                outer.push(inner);
                            } else {
                                success = false;
                            }
                        } else {
                            success = false;
                        }
                    } else {
                        success = false;
                    }
                    if !success {
                        break;
                    }
                }
                if success && !outer.is_empty() {
                    return Some(outer);
                }
            }
        }
    }

    if let Some(arr) = val.as_array() {
        let mut outer = Vec::new();
        for item in arr {
            if let Some(inner_arr) = item.as_array() {
                let mut inner = Vec::new();
                for f_val in inner_arr {
                    if let Some(f) = f_val.as_f64() {
                        inner.push(f as f32);
                    } else {
                        // Skip if not a float array
                        return None;
                    }
                }
                outer.push(inner);
            } else {
                return None;
            }
        }
        return Some(outer);
    }

    if let Some(obj) = val.as_object() {
        for key in &["embeddings", "data", "model_output", "predictions", "output"] {
            if let Some(sub_val) = obj.get(*key) {
                if let Some(embs) = extract_embeddings(sub_val) {
                    return Some(embs);
                }
            }
        }

        // Deep-scan other object fields
        for (_, sub_val) in obj {
            if let Some(embs) = extract_embeddings(sub_val) {
                return Some(embs);
            }
        }
    }

    None
}

#[async_trait::async_trait]
impl Embedder for BasetenEmbedder {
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
                message: "Baseten returned empty embeddings".to_string(),
            })
        }
    }

    async fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        let mut all_truncated = Vec::with_capacity(texts.len());

        // Split texts into chunks of max 128 elements to respect Baseten API payload limit
        for chunk_texts in texts.chunks(128) {
            let payload = serde_json::json!({
                "model": self.model_name,
                "input": chunk_texts
            });

            let mut req = self.client.post(&self.base_url).json(&payload);

            if !self.api_key.is_empty() {
                req = req.header("Authorization", format!("Api-Key {}", self.api_key));
            }

            let resp = req.send().await.map_err(|e| crate::error::Error::Config {
                message: format!("Baseten Cloud HTTP request failed: {e}"),
            })?;

            if !resp.status().is_success() {
                let status = resp.status();
                let error_text = resp.text().await.unwrap_or_default();
                return Err(crate::error::Error::Config {
                    message: format!("Baseten Cloud returned error {status}: {error_text}"),
                });
            }

            let body: serde_json::Value = resp.json().await.map_err(|e| crate::error::Error::Config {
                message: format!("Failed to parse Baseten Cloud response as JSON: {e}"),
            })?;

            let embeddings = extract_embeddings(&body).ok_or_else(|| crate::error::Error::Config {
                message: format!("Failed to extract embeddings array from Baseten response body: {}", body),
            })?;

            // Slice/Truncate each embedding to self.dimensions (Matryoshka representation truncation)
            let truncated: Vec<Vec<f32>> = embeddings
                .into_iter()
                .map(|mut emb| {
                    if emb.len() > self.dimensions {
                        emb.truncate(self.dimensions);
                    }
                    emb
                })
                .collect();

            all_truncated.extend(truncated);
        }

        Ok(all_truncated)
    }
}
