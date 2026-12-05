use crate::storage::traits::Storage;
pub mod types;
pub mod core;
#[cfg(test)]
pub mod tests;

use std::path::Path;
use crate::error::{CommandError, Result};
use crate::cli::commands::open_storage;
use crate::embedding::create_embedder;
use crate::cli::output::OutputFormat;

use crate::error::OpencodeConfigError;
use self::types::{AskResponse, TokenUsage};
use self::core::hash::{generate_params_hash, generate_exact_cache_key};
use self::core::cache::{validate_cache_dependencies, evaluate_semantic_hit};
use self::core::retrieval::fetch_context;
use self::core::prompt::{format_context_snippets, build_gemini_payload};
use self::core::api::parse_gemini_response;

/// Executes the RAG `ask` Q&A loop over the codebase context with injection, tuning, and semantic caching.
pub async fn cmd_ask(
    db_path: &Path,
    query: &str,
    top_k: usize,
    threshold: f32,
    mode: &str,
    rrf_k: u32,
    buffer_filter: Option<&str>,
    model: &str,
    system_prompt: Option<&str>,
    prompt_prefix: Option<&str>,
    prompt_suffix: Option<&str>,
    temperature: Option<f32>,
    top_p: Option<f32>,
    top_k_model: Option<u32>,
    thinking: bool,
    format: OutputFormat,
) -> Result<String> {
    let storage = open_storage(db_path).await?;
    let start_time = std::time::Instant::now();

    // 1. Generate deterministic parameter configuration hash
    let params_hash = generate_params_hash(
        model, system_prompt, prompt_prefix, prompt_suffix, temperature, top_p, top_k_model, thinking,
    );

    // 2. Generate exact query cache key
    let exact_cache_key = generate_exact_cache_key(query, &params_hash);

    // Retrieve current database content hashes for cache validation
    let buffers = storage.list_buffers().await?;
    let mut current_hashes = std::collections::HashMap::new();
    for b in buffers {
        if let Some(ref path) = b.source {
            current_hashes.insert(path.to_string_lossy().to_string(), b.metadata.content_hash.clone());
        }
    }

    // Stage 1 Check: Fast Exact Match
    if let Ok(Some((_, cached_answer, prompt_tokens, candidates_tokens, total_tokens, deps))) = storage.get_cached_query(&exact_cache_key).await {
        if validate_cache_dependencies(&deps, &current_hashes) {
            eprintln!("[PROBE] [Cache Hit] Serving exact cached RAG response for query: \"{}\"", query);
            let response = AskResponse {
                query: query.to_string(),
                answer: cached_answer,
                cached: true,
                cache_type: Some("exact".to_string()),
                usage: TokenUsage { prompt_tokens, candidates_tokens, total_tokens },
            };
            return format_response(&response, format);
        }
    }

    let embedder = create_embedder(true)?;
    let query_embedding = embedder.embed(query).await?;

    // Stage 2 Check: Semantic Paraphrase Match (Threshold >= 0.96)
    if let Ok(cached_queries) = storage.get_all_cached_queries().await {
        if let Some((score, hit)) = evaluate_semantic_hit(&query_embedding, &cached_queries, &params_hash, 0.96) {
            let (_, _, _, _, cached_answer, prompt_tokens, candidates_tokens, total_tokens, deps) = hit;
            if validate_cache_dependencies(deps, &current_hashes) {
                eprintln!("[PROBE] [Semantic Cache Hit] Query matched past query (Similarity: {:.3})", score);
                let response = AskResponse {
                    query: query.to_string(),
                    answer: cached_answer.clone(),
                    cached: true,
                    cache_type: Some(format!("semantic (score: {:.3})", score)),
                    usage: TokenUsage { prompt_tokens: *prompt_tokens, candidates_tokens: *candidates_tokens, total_tokens: *total_tokens },
                };
                return format_response(&response, format);
            }
        }
    }

    // Perform Hybrid Search
    let results = fetch_context(&storage, embedder.as_ref(), query, top_k, threshold, mode, rrf_k, buffer_filter).await?;

    if results.is_empty() {
        let response = AskResponse {
            query: query.to_string(),
            answer: "No relevant code snippets were found in the index matching your query.".to_string(),
            cached: false,
            cache_type: None,
            usage: TokenUsage { prompt_tokens: 0, candidates_tokens: 0, total_tokens: 0 },
        };
        return format_response(&response, format);
    }

    let context_str = format_context_snippets(&results);

    // Retrieve API key from environment
    let api_key = std::env::var("GOOGLE_API_KEY")
        .or_else(|_| std::env::var("GEMINI_API_KEY"))
        .map_err(|_| crate::Error::Command(CommandError::ExecutionFailed(
            "API key not found. Please export GOOGLE_API_KEY or GEMINI_API_KEY.".to_string()
        )))?;

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        model, api_key
    );

    let payload = build_gemini_payload(
        query, &context_str, model, system_prompt, prompt_prefix, prompt_suffix, temperature, top_p, top_k_model, thinking
    );

    let client = reqwest::Client::new();
    let res = client.post(&url)
        .json(&payload)
        .send()
        .await
        .map_err(|e| crate::Error::Command(CommandError::ExecutionFailed(format!("Google API request failed: {}", e))))?;

    let status = res.status();
    if !status.is_success() {
        let err_body = res.text().await.unwrap_or_default();
        return Err(crate::Error::Command(CommandError::ExecutionFailed(format!("Google API Error: HTTP {}\nResponse: {}", status, err_body))));
    }

    let json_res: serde_json::Value = res.json().await.map_err(|e| {
        crate::Error::Command(CommandError::ExecutionFailed(format!("Failed to parse Google API response JSON: {}", e)))
    })?;

    let (text, usage) = parse_gemini_response(&json_res)?;

    // Gather dependency file hashes for caching
    let mut dependency_hashes = std::collections::HashMap::new();
    for r in &results {
        if let Some(ref path) = r.file_path {
            if let Some(hash) = current_hashes.get(path) {
                dependency_hashes.insert(path.clone(), hash.clone());
            }
        }
    }

    // Cache the query result
    let _ = storage.save_cached_query(
        &exact_cache_key,
        query,
        &query_embedding,
        &params_hash,
        &text,
        usage.prompt_tokens,
        usage.candidates_tokens,
        usage.total_tokens,
        &dependency_hashes,
    ).await;

    eprintln!("[PROBE] [Finish] Elapsed: {:.3}s", start_time.elapsed().as_secs_f32());

    let response = AskResponse {
        query: query.to_string(),
        answer: text,
        cached: false,
        cache_type: None,
        usage,
    };

    format_response(&response, format)
}

fn format_response(response: &AskResponse, format: OutputFormat) -> Result<String> {
    match format {
        OutputFormat::Json | OutputFormat::Ndjson => {
            Ok(serde_json::to_string_pretty(response).unwrap_or_else(|_| "{}".to_string()))
        }
        OutputFormat::Text => {
            let cache_str = if response.cached {
                format!(" [CACHE HIT: {}]", response.cache_type.as_deref().unwrap_or("exact"))
            } else {
                "".to_string()
            };
            Ok(format!(
                "{}\n\n---\n*Tokens Used: {} total ({} input context, {} generated output){}*",
                response.answer, response.usage.total_tokens, response.usage.prompt_tokens, response.usage.candidates_tokens, cache_str
            ))
        }
    }
}




/// Pure function to validate and prepare the input configuration for ask

// --- Pure Functions ---

use self::types::{
    PrepareAskConfigInput, PrepareAskConfigOutput,
    FormatAskOutputInput, FormatAskOutputResult,
};

/// Pure function to validate and prepare the input configuration for ask
pub fn prepare_ask_config(input: PrepareAskConfigInput) -> std::result::Result<PrepareAskConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareAskConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareAskConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for ask
pub fn format_ask_output(input: FormatAskOutputInput) -> FormatAskOutputResult {
    if input.success {
        FormatAskOutputResult {
            output_message: format!("Ask completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatAskOutputResult {
            output_message: format!("Ask failed to process items."),
        }
    }
}
