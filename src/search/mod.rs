//! Hybrid search with semantic and lexical retrieval.

mod rrf;
mod reranker;

pub use rrf::{RrfConfig, reciprocal_rank_fusion, weighted_rrf};
pub use reranker::QwenReranker;

use crate::embedding::Embedder;
use crate::error::Result;
use crate::storage::{SqliteStorage, Storage};
use std::collections::HashMap;
use libsql::params;

/// Default similarity threshold for semantic search.
pub const DEFAULT_SIMILARITY_THRESHOLD: f32 = 0.0;

/// Default number of results to return.
pub const DEFAULT_TOP_K: usize = 10;

/// Search result with chunk ID and combined score.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SearchResult {
    /// Chunk ID.
    pub chunk_id: i64,
    /// Buffer ID this chunk belongs to.
    pub buffer_id: i64,
    /// Sequential index within the buffer (0-based, for temporal ordering).
    pub index: usize,
    /// Whether this chunk contains a primary definition.
    pub is_definition: bool,
    /// Combined RRF score (higher is better).
    pub score: f64,
    /// Semantic similarity score (if available).
    pub semantic_score: Option<f32>,
    /// BM25 score (if available).
    pub bm25_score: Option<f64>,
    /// Content preview (first N characters, if requested).
    pub content_preview: Option<String>,
    /// File path or source name.
    pub file_path: Option<String>,
}

/// Configuration for hybrid search.
#[derive(Debug, Clone)]
pub struct SearchConfig {
    /// Maximum number of results to return.
    pub top_k: usize,
    /// Minimum similarity threshold for semantic results.
    pub similarity_threshold: f32,
    /// RRF k parameter (default 60).
    pub rrf_k: u32,
    /// Whether to include semantic search.
    pub use_semantic: bool,
    /// Whether to include BM25 search.
    pub use_bm25: bool,
}

impl Default for SearchConfig {
    fn default() -> Self {
        Self {
            top_k: DEFAULT_TOP_K,
            similarity_threshold: DEFAULT_SIMILARITY_THRESHOLD,
            rrf_k: 60,
            use_semantic: true,
            use_bm25: true,
        }
    }
}

/// Default preview length in characters.
pub const DEFAULT_PREVIEW_LEN: usize = 150;

impl SearchResult {
    /// Creates a new search result, looking up chunk metadata from storage.
    ///
    /// Returns `None` if the chunk cannot be found.
    async fn from_chunk_id(
        storage: &SqliteStorage,
        chunk_id: i64,
        score: f64,
        semantic_score: Option<f32>,
        bm25_score: Option<f64>,
    ) -> Option<Self> {
        // Use async/await for get_chunk and get_buffer
        if let Ok(Some(chunk)) = storage.get_chunk(chunk_id).await {
            let file_path = if let Ok(Some(buffer)) = storage.get_buffer(chunk.buffer_id).await {
                buffer.source.map(|p| p.to_string_lossy().to_string()).or(buffer.name)
            } else {
                None
            };
            Some(Self {
                chunk_id,
                buffer_id: chunk.buffer_id,
                index: chunk.index,
                is_definition: chunk.metadata.is_definition,
                score,
                semantic_score,
                bm25_score,
                content_preview: None,
                file_path,
            })
        } else {
            None
        }
    }
}

/// Populates content previews for search results.
///
/// #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]Arguments
///
/// * `storage` - The storage backend.
/// * `results` - Search results to populate.
/// * `preview_len` - Maximum preview length in bytes.
///
/// #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]Errors
///
/// Returns an error if chunk retrieval fails.
pub async fn populate_previews(
    storage: &SqliteStorage,
    results: &mut [SearchResult],
    preview_len: usize,
) -> Result<()> {
    if results.is_empty() {
        return Ok(());
    }

    for result in results.iter_mut() {
        if let Ok(Some(chunk)) = storage.get_chunk(result.chunk_id).await {
            // Small-to-Big Retrieval: Fetch preceding and succeeding chunks to expand context
            let mut content = chunk.content.clone();
            if let Ok(all_chunks) = storage.get_chunks(chunk.buffer_id).await {
                if let Some(curr_pos) = all_chunks.iter().position(|c| c.id == chunk.id) {
                    let mut expanded = String::new();
                    if curr_pos > 0 {
                        expanded.push_str(&all_chunks[curr_pos - 1].content);
                        expanded.push_str("\n\n");
                    }
                    expanded.push_str(&chunk.content);
                    if curr_pos + 1 < all_chunks.len() {
                        expanded.push_str("\n\n");
                        expanded.push_str(&all_chunks[curr_pos + 1].content);
                    }
                    content = expanded;
                }
            }

            let preview = if content.len() <= preview_len {
                content
            } else {
                // Find a valid UTF-8 boundary
                let end = crate::io::find_char_boundary(&content, preview_len);
                let mut preview = content[..end].to_string();
                if end < content.len() {
                    preview.push_str("...");
                }
                preview
            };
            result.content_preview = Some(preview);
        }
    }
    Ok(())
}

impl SearchConfig {
    /// Creates a new search config with default values.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the top-k limit.
    #[must_use]
    pub const fn with_top_k(mut self, top_k: usize) -> Self {
        self.top_k = top_k;
        self
    }

    /// Sets the similarity threshold.
    #[must_use]
    pub const fn with_threshold(mut self, threshold: f32) -> Self {
        self.similarity_threshold = threshold;
        self
    }

    /// Sets the RRF k parameter.
    #[must_use]
    pub const fn with_rrf_k(mut self, k: u32) -> Self {
        self.rrf_k = k;
        self
    }

    /// Enables or disables semantic search.
    #[must_use]
    pub const fn with_semantic(mut self, enabled: bool) -> Self {
        self.use_semantic = enabled;
        self
    }

    /// Enables or disables BM25 search.
    #[must_use]
    pub const fn with_bm25(mut self, enabled: bool) -> Self {
        self.use_bm25 = enabled;
        self
    }
}

/// Performs hybrid search combining semantic and BM25 results.
///
/// If both methods are enabled in the `SearchConfig`, this queries both
/// the vector embeddings and the FTS5 index, then ranks the combined output
/// utilizing Reciprocal Rank Fusion (RRF).
///
/// #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]Arguments
///
/// * `storage` - The storage backend.
/// * `embedder` - The embedding generator.
/// * `query` - The search query text.
/// * `config` - Search configuration.
///
/// #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]Errors
///
/// Returns an error if the underlying database operations fail.
pub async fn hybrid_search(
    storage: &SqliteStorage,
    embedder: &dyn Embedder,
    query: &str,
    config: &SearchConfig,
) -> Result<Vec<SearchResult>> {
    let mut semantic_results: Vec<(i64, f32)> = Vec::new();
    let mut bm25_results: Vec<(i64, f64)> = Vec::new();

    // Semantic search
    if config.use_semantic {
        semantic_results = semantic_search(storage, embedder, query, config).await?;
    }

    // BM25 search
    if config.use_bm25 {
        bm25_results = storage.search_fts(query, config.top_k * 2).await?;
    }

    // Pre-fetch the file-level architectural Context Embeddings and compute similarity map
    let mut context_map: HashMap<i64, f64> = HashMap::new();
    if config.use_semantic {
        let prefixed_query = format!("Instruct: Given a web search query, retrieve relevant codebase snippets that answer the query.\nQuery: {}", query);
        if let Ok(query_embedding) = embedder.embed(&prefixed_query).await {
            let query_embedding_json = serde_json::to_string(&query_embedding).unwrap_or_default();
            if let Ok(mut context_stmt) = storage.conn.prepare(
                "SELECT id, (1.0 - vector_distance_cos(context_embedding, vector32(json(?)))) as similarity 
                 FROM buffers 
                 WHERE context_embedding IS NOT NULL"
            ).await {
                if let Ok(mut context_rows) = context_stmt.query(params![query_embedding_json]).await {
                    while let Ok(Some(row)) = context_rows.next().await {
                        if let Ok(id) = row.get::<i64>(0) {
                            if let Ok(similarity) = row.get::<f64>(1) {
                                context_map.insert(id, similarity);
                            }
                        }
                    }
                }
            }
        }
    }

    // If only one type of search is enabled, return those results directly
    let mut results: Vec<SearchResult> = if !config.use_semantic {
        let mut list = Vec::new();
        for (chunk_id, score) in bm25_results.into_iter().take(config.top_k * 2) {
            if let Some(mut r) = SearchResult::from_chunk_id(storage, chunk_id, score, None, Some(score)).await {
                if r.is_definition { r.score *= 1.5; }
                list.push(r);
            }
        }
        list
    } else if !config.use_bm25 {
        let mut list = Vec::new();
        for (chunk_id, score) in semantic_results.into_iter().take(config.top_k * 2) {
            if let Some(mut r) = SearchResult::from_chunk_id(storage, chunk_id, f64::from(score), Some(score), None).await {
                if r.is_definition { r.score *= 1.5; }
                // Apply Context Multiplier: Boost chunks from highly relevant files
                if let Some(context_sim) = context_map.get(&r.buffer_id) {
                    if *context_sim >= 0.55 {
                        r.score *= 1.3;
                    }
                }
                list.push(r);
            }
        }
        list
    } else {
        // Combine using RRF
        let rrf_config = RrfConfig::new(config.rrf_k);

        // Convert to ranked lists (already sorted by score descending)
        let semantic_ranked: Vec<i64> = semantic_results.iter().map(|(id, _)| *id).collect();
        let bm25_ranked: Vec<i64> = bm25_results.iter().map(|(id, _)| *id).collect();

        let fused = reciprocal_rank_fusion(&[&semantic_ranked, &bm25_ranked], &rrf_config);

        // Build result with original scores
        let semantic_map: std::collections::HashMap<i64, f32> = semantic_results.into_iter().collect();
        let bm25_map: std::collections::HashMap<i64, f64> = bm25_results.into_iter().collect();

        let mut list = Vec::new();
        for (chunk_id, rrf_score) in fused.into_iter().take(config.top_k * 2) {
            if let Some(mut r) = SearchResult::from_chunk_id(
                storage,
                chunk_id,
                rrf_score,
                semantic_map.get(&chunk_id).copied(),
                bm25_map.get(&chunk_id).copied(),
            )
            .await {
                // Apply Definition Boost (Entire.io heuristic for Hit@1)
                // If the chunk metadata flags it as a primary definition, artificially inflate its RRF score.
                if r.is_definition {
                    r.score *= 1.5; 
                }
                // Apply Context Multiplier: Boost chunks from highly relevant files
                if let Some(context_sim) = context_map.get(&r.buffer_id) {
                    if *context_sim >= 0.55 {
                        r.score *= 1.3;
                    }
                }
                list.push(r);
            }
        }
        list
    };

    // Path-aware ranking heuristics (Entire.io blog findings)
    for res in &mut results {
        if let Some(ref path) = res.file_path {
            let path_lower = path.to_lowercase();
            
            // Phase 2 Penalty: Tests, Vendor, and Generated Code
            if path_lower.contains("test") 
                || path_lower.contains(".spec") 
                || path_lower.contains("vendor") 
                || path_lower.ends_with(".d.ts") 
                || path_lower.contains("/dist/") 
                || path_lower.contains("/build/") 
            {
                res.score *= 0.6; // Heavily penalize support/generated files
            } 
            // Phase 2 Boost: Core Domain, Entities, and Application Entrypoints
            else if path_lower.contains("/domain/") 
                || path_lower.contains("/entities/") 
                || path_lower.contains("/core/") 
                || path_lower.contains("main.") 
                || path_lower.contains("index.") 
            {
                res.score *= 1.3; // Boost core architectural files
            }
            // Standard source boost
            else if path_lower.contains("/src/") || path_lower.contains("/lib/") {
                res.score *= 1.1; 
            }
        }
    }

    // Re-sort based on the adjusted score
    results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));

    // Perform Qwen3 Cross-Encoder Reranking if API credentials are configured (or use fallback)
    let api_key = std::env::var("OLLAMA_CLOUD_API_KEY")
        .unwrap_or_else(|_| "".to_string());
    let base_url = std::env::var("OLLAMA_CLOUD_URL")
        .unwrap_or_else(|_| "http://localhost:11434/api".to_string());
    let model_name = std::env::var("OLLAMA_RERANK_MODEL")
        .unwrap_or_else(|_| "qwen2.5:8b".to_string());

    let reranker = QwenReranker::new(api_key, base_url, model_name);

    // Retrieve Top 40 candidates from our fused + heuristic results for high-precision cross-attention reranking
    let candidates_to_rerank: Vec<SearchResult> = results.iter().cloned().take(40).collect();
    
    if !candidates_to_rerank.is_empty() {
        // Fetch raw content for each chunk to send to Cross-Encoder
        let mut candidates_with_content = Vec::with_capacity(candidates_to_rerank.len());
        for res in &candidates_to_rerank {
            if let Ok(Some(chunk)) = storage.get_chunk(res.chunk_id).await {
                candidates_with_content.push((res.chunk_id, chunk.content));
            }
        }

        let reranked = reranker.rerank(query, &candidates_with_content).await?;
        // Map the sorted chunk IDs back to their SearchResult structures
        let mut reranked_results = Vec::with_capacity(results.len());
        let results_map: std::collections::HashMap<i64, SearchResult> = results.into_iter().map(|r| (r.chunk_id, r)).collect();
        
        for (chunk_id, rerank_score) in reranked {
            if let Some(mut res) = results_map.get(&chunk_id).cloned() {
                // Update the score to reflect the true Cross-Encoder score
                res.score = rerank_score;
                reranked_results.push(res);
            }
        }

        // Append any leftover results that weren't in the Top 40 reranked set (preserving broad coverage)
        for (chunk_id, res) in results_map {
            if !reranked_results.iter().any(|r| r.chunk_id == chunk_id) {
                reranked_results.push(res);
            }
        }

        results = reranked_results;
    }

    // Finally truncate to requested top_k
    results.truncate(config.top_k);

    Ok(results)
}

/// Performs semantic similarity search.
///
/// Uses cosine similarity between query embedding and stored chunk embeddings.
async fn semantic_search(
    storage: &SqliteStorage,
    embedder: &dyn Embedder,
    query: &str,
    config: &SearchConfig,
) -> Result<Vec<(i64, f32)>> {
    // Strategy 3: Always prepend specific Qwen query instruction for maximum alignment
    let prefixed_query = format!("Instruct: Given a web search query, retrieve relevant codebase snippets that answer the query.\nQuery: {}", query);
    let query_embedding = embedder.embed(&prefixed_query).await?;
    let query_embedding_json = serde_json::to_string(&query_embedding).unwrap_or_default();

    // Query native libsql vector32 index directly using cosine distance
    // In libsql: distance of 0.0 means identical, 2.0 means opposite.
    // Therefore, Similarity = 1.0 - distance
    let mut stmt = storage.conn.prepare(
        "SELECT id, (1.0 - vector_distance_cos(embedding, vector32(json(?)))) as similarity 
         FROM chunks 
         WHERE embedding IS NOT NULL 
         ORDER BY similarity DESC 
         LIMIT ?"
    ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

    let mut rows = stmt.query(params![query_embedding_json, (config.top_k * 5) as i64])
        .await
        .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

    let mut results = Vec::new();
    while let Some(row) = rows.next().await.map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
        let id: i64 = row.get(0).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
        let similarity: f64 = row.get(1).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
        results.push((id, similarity as f32));
    }

    // Filter by threshold
    results.retain(|(_, sim)| *sim >= config.similarity_threshold);
    
    Ok(results)
}

/// Performs semantic-only vector similarity search over chunk embeddings.
///
/// #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]Errors
///
/// Returns an error if the embedding or storage queries fail.
pub async fn search_semantic(
    storage: &SqliteStorage,
    embedder: &dyn Embedder,
    query: &str,
    top_k: usize,
    threshold: f32,
) -> Result<Vec<SearchResult>> {
    let config = SearchConfig::new()
        .with_top_k(top_k)
        .with_threshold(threshold)
        .with_semantic(true)
        .with_bm25(false);

    hybrid_search(storage, embedder, query, &config).await
}

/// Performs BM25-only search.
///
/// #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]Arguments
///
/// * `storage` - The storage backend.
/// * `query` - The search query text.
/// * `top_k` - Maximum number of results.
///
/// #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]Errors
///
/// Returns an error if search fails.
pub async fn search_bm25(
    storage: &SqliteStorage,
    query: &str,
    top_k: usize,
) -> Result<Vec<SearchResult>> {
    let raw_results = storage.search_fts(query, top_k).await?;
    let mut results = Vec::new();

    for (chunk_id, score) in raw_results {
        if let Some(r) = SearchResult::from_chunk_id(storage, chunk_id, score, None, Some(score)).await {
            results.push(r);
        }
    }

    Ok(results)
}

/// Generates and stores embeddings for all chunks in a buffer.
///
/// #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]Errors
///
/// Returns an error if embedding generation or storage fails.
pub async fn embed_buffer_chunks(
    storage: &mut SqliteStorage,
    embedder: &dyn Embedder,
    buffer_id: i64,
) -> Result<usize> {
    // Await get_chunks
    let chunks = storage.get_chunks(buffer_id).await?;

    if chunks.is_empty() {
        return Ok(0);
    }

    let file_path = if let Ok(Some(buffer)) = storage.get_buffer(buffer_id).await {
        buffer.source.map(|p| p.to_string_lossy().to_string()).or(buffer.name).unwrap_or_else(|| "unknown".to_string())
    } else {
        "unknown".to_string()
    };

    let mut roles_str = String::new();
    let mut deps_str = String::new();
    if let Ok(Some(buffer)) = storage.get_buffer(buffer_id).await {
        if let Some(ref r) = buffer.roles {
            roles_str = r.join(", ");
        }
        if let Some(ref d) = buffer.dependencies {
            deps_str = d.join(", ");
        }
    }

    // Collect chunk texts for batch embedding, applying Qwen3-Embedding instructions & metadata context injection
    let texts_owned: Vec<String> = chunks.iter().map(|c| {
        format!(
            "Instruct: Given a code snippet, represent it for a code search engine.\nQuery:\n// --- METADATA ---\nFile: {}\nRoles: {}\nDependencies: {}\n// --- CODE ---\n{}",
            file_path, roles_str, deps_str, c.content
        )
    }).collect();
    let texts: Vec<&str> = texts_owned.iter().map(|s| s.as_str()).collect();

    // Generate embeddings in batch
    let embeddings = embedder.embed_batch(&texts).await?;

    let mut count = 0;
    for (i, chunk) in chunks.iter().enumerate() {
        if let Some(chunk_id) = chunk.id {
            if i < embeddings.len() {
                storage.store_embedding(chunk_id, &embeddings[i], embedder.model_name()).await?;
                count += 1;
            }
        }
    }

    Ok(count)
}
