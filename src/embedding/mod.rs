//! Embedding generation for semantic search.
//!
//! Provides embedding generation using Ollama, Baseten, or DeepInfra Cloud.

mod google;
mod ollama;
mod baseten;
mod deepinfra;

pub use google::GoogleEmbedder;
pub use ollama::OllamaEmbedder;
pub use baseten::BasetenEmbedder;
pub use deepinfra::DeepInfraEmbedder;

use crate::Result;

/// Default embedding dimensions for the fallback model.
pub const DEFAULT_DIMENSIONS: usize = 1024;

/// Trait for embedding generators.
///
/// Implementations must be thread-safe (`Send + Sync`) to support parallel
/// embedding generation during chunk loading.
#[async_trait::async_trait]
pub trait Embedder: Send + Sync {
    /// Returns the embedding dimensions.
    fn dimensions(&self) -> usize;

    /// Returns the model name/version identifier.
    ///
    /// This is stored with embeddings to detect model changes.
    fn model_name(&self) -> &'static str;

    /// Generates an embedding for the given text.
    ///
    /// # Errors
    ///
    /// Returns an error if embedding generation fails.
    async fn embed(&self, text: &str) -> Result<Vec<f32>>;

    /// Generates embeddings for multiple texts.
    ///
    /// The default implementation calls `embed` for each text sequentially.
    /// Implementations may override this for batch optimization.
    ///
    /// # Errors
    ///
    /// Returns an error if embedding generation fails for any text.
    async fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        let mut results = Vec::with_capacity(texts.len());
        for t in texts {
            results.push(self.embed(t).await?);
        }
        Ok(results)
    }
}

/// Creates the default embedder.
///
/// # Errors
///
/// Returns an error if embedder initialization fails.
pub fn create_embedder(is_search: bool) -> Result<Box<dyn Embedder>> {
    // Custom permissive .env loader to bypass `dotenvy` strictness
    let env_candidates: Vec<std::path::PathBuf> = [
        std::env::var("OPENCODE_ENV_FILE").ok().map(std::path::PathBuf::from),
        Some(std::path::PathBuf::from(".env.dev")),
        Some(std::path::PathBuf::from(".env")),
    ]
    .into_iter()
    .flatten()
    .collect();

    for env_path in env_candidates {
        if let Ok(content) = std::fs::read_to_string(&env_path) {
            for line in content.lines() {
                let line = line.trim();
                if line.starts_with('#') || !line.contains('=') {
                    continue;
                }
                if let Some((key, val)) = line.split_once('=') {
                    let clean_val = val.trim_matches(|c| c == '"' || c == '\'');
                    // unsafe required in newer Rust versions for env::set_var
                    // We're setting this synchronously at startup, so it's fine.
                    #[allow(unsafe_code)]
                    unsafe {
                        std::env::set_var(key.trim(), clean_val);
                    }
                }
            }
            break;
        }
    }

    // Default dimensions size to match Qwen3-Embedding-8B (4096)
    let dimensions = std::env::var("OLLAMA_EMBED_DIMENSIONS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(4096);

    // If we are performing a search and DEEPINFRA_API_KEY is present, prioritize DeepInfra Cloud
    if is_search {
        if let Ok(deepinfra_key) = std::env::var("DEEPINFRA_API_KEY").or_else(|_| std::env::var("DEEP_INFRA_API_KEY")) {
            let deepinfra_url = std::env::var("DEEPINFRA_URL")
                .unwrap_or_else(|_| "https://api.deepinfra.com/v1/openai/embeddings".to_string());
            let deepinfra_model = std::env::var("DEEPINFRA_MODEL")
                .unwrap_or_else(|_| "Qwen/Qwen3-Embedding-8B-batch".to_string());

            return Ok(Box::new(DeepInfraEmbedder::new(deepinfra_key, deepinfra_url, deepinfra_model, dimensions)));
        }
    }

    // If BASETEN_API_KEY is configured in the environment, use Baseten Cloud
    if let Ok(baseten_key) = std::env::var("BASETEN_API_KEY") {
        let baseten_url = std::env::var("BASETEN_URL")
            .unwrap_or_else(|_| "https://model-3yd7gok3.api.baseten.co/environments/production/predict".to_string());
        let baseten_model = std::env::var("BASETEN_MODEL")
            .unwrap_or_else(|_| "qwen3-embedding-8b".to_string());

        return Ok(Box::new(BasetenEmbedder::new(baseten_key, baseten_url, baseten_model, dimensions)));
    }

    let api_key = std::env::var("OLLAMA_CLOUD_API_KEY")
        .unwrap_or_else(|_| "".to_string());

    let base_url = std::env::var("OLLAMA_CLOUD_URL")
        .unwrap_or_else(|_| "http://localhost:11434/api".to_string());

    let model_name = std::env::var("OLLAMA_EMBED_MODEL")
        .unwrap_or_else(|_| "qwen3-embedding:latest".to_string());

    Ok(Box::new(OllamaEmbedder::new(api_key, base_url, model_name, dimensions)))
}

/// Computes cosine similarity between two embedding vectors.
///
/// Returns a value between -1.0 (opposite) and 1.0 (identical).
/// For normalized vectors (L2 norm = 1), this is equivalent to the dot product.
///
/// # Panics
///
/// Does not panic but returns 0.0 if vectors have different lengths or zero magnitude.
#[must_use]
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() {
        return 0.0;
    }

    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let mag_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let mag_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if mag_a == 0.0 || mag_b == 0.0 {
        return 0.0;
    }

    dot / (mag_a * mag_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal embedder that does NOT override `embed_batch`, so tests can
    /// exercise the default trait implementation deterministically.
    struct StubEmbedder;

    #[async_trait::async_trait]
    impl Embedder for StubEmbedder {
        fn dimensions(&self) -> usize {
            3
        }

        fn model_name(&self) -> &'static str {
            "stub"
        }

        async fn embed(&self, _text: &str) -> Result<Vec<f32>> {
            Ok(vec![1.0, 2.0, 3.0])
        }
    }

    #[test]
    fn test_cosine_similarity_identical() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![1.0, 0.0, 0.0];
        let sim = cosine_similarity(&a, &b);
        assert!((sim - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_cosine_similarity_orthogonal() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![0.0, 1.0, 0.0];
        let sim = cosine_similarity(&a, &b);
        assert!(sim.abs() < 1e-6);
    }

    #[test]
    fn test_cosine_similarity_opposite() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![-1.0, 0.0, 0.0];
        let sim = cosine_similarity(&a, &b);
        assert!((sim + 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_cosine_similarity_different_lengths() {
        let a = vec![1.0, 0.0];
        let b = vec![1.0, 0.0, 0.0];
        let sim = cosine_similarity(&a, &b);
        assert!(sim.abs() < 1e-6);
    }

    #[test]
    fn test_cosine_similarity_zero_vector() {
        let a = vec![0.0, 0.0, 0.0];
        let b = vec![1.0, 0.0, 0.0];
        let sim = cosine_similarity(&a, &b);
        assert!(sim.abs() < 1e-6);
    }

    #[tokio::test]
    async fn test_embed_batch_default_impl() {
        let embedder = StubEmbedder;
        let texts = vec!["hello", "world", "test"];
        let embeddings = embedder.embed_batch(&texts).await.unwrap();

        assert_eq!(embeddings.len(), 3);
        for embedding in &embeddings {
            assert_eq!(embedding.len(), embedder.dimensions());
        }
    }

    #[tokio::test]
    async fn test_embed_batch_empty() {
        let embedder = StubEmbedder;
        let texts: Vec<&str> = vec![];
        let embeddings = embedder.embed_batch(&texts).await.unwrap();
        assert!(embeddings.is_empty());
    }
}
