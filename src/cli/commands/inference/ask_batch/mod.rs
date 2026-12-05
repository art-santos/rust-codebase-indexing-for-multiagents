pub mod types;
#[cfg(test)]
pub mod tests;

use std::path::Path;
use std::sync::Arc;
use std::io::Read;
use futures::StreamExt;

use crate::storage::{Storage, traits::Storage as _};
use crate::error::{CommandError, Result};
use crate::cli::commands::open_storage;
use crate::embedding::{create_embedder, cosine_similarity};
use crate::cli::output::OutputFormat;

use super::ask::core::hash::{generate_params_hash, generate_exact_cache_key};
use super::ask::core::cache::{validate_cache_dependencies, evaluate_semantic_hit};
use super::ask::core::retrieval::fetch_context;
use super::ask::core::prompt::{format_context_snippets, build_gemini_payload};
use super::ask::core::api::parse_gemini_response;
use crate::cli::commands::inference::ask_batch::types::TokenUsage as BatchTokenUsage;
use crate::error::OpencodeConfigError;
use self::types::{BatchQueryResult, TokenUsage};

/// Executes parallel RAG Q&A queries on stdin JSON array using tokio and futures.
pub async fn cmd_ask_batch(
    db_path: &Path,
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
    let start_time = std::time::Instant::now();

    let mut stdin_buffer = String::new();
    std::io::stdin().read_to_string(&mut stdin_buffer).map_err(|e| {
        crate::Error::Command(CommandError::ExecutionFailed(format!("Failed to read batch queries from stdin: {}", e)))
    })?;

    let queries: Vec<String> = serde_json::from_str(&stdin_buffer).map_err(|e| {
        crate::Error::Command(CommandError::ExecutionFailed(format!("Invalid input: Stdin must be a valid JSON array of strings: {}", e)))
    })?;

    if queries.is_empty() {
        return Ok("[]".to_string());
    }

    let storage = Arc::new(open_storage(db_path).await?);
    let embedder = Arc::new(create_embedder(true)?);
    let http_client = Arc::new(reqwest::Client::new());

    let buffers = storage.list_buffers().await?;
    let mut current_hashes = std::collections::HashMap::new();
    for b in buffers {
        if let Some(ref path) = b.source {
            current_hashes.insert(path.to_string_lossy().to_string(), b.metadata.content_hash.clone());
        }
    }
    let current_hashes_arc = Arc::new(current_hashes);

    let buffer_filter_owned = buffer_filter.map(std::string::ToString::to_string);
    let model_owned = model.to_string();
    let mode_owned = mode.to_string();
    let sys_prompt_owned = system_prompt.map(std::string::ToString::to_string);
    let prefix_owned = prompt_prefix.map(std::string::ToString::to_string);
    let suffix_owned = prompt_suffix.map(std::string::ToString::to_string);

    let task_futures = queries.into_iter().map(|query| {
        let storage = Arc::clone(&storage);
        let embedder = Arc::clone(&embedder);
        let http_client = Arc::clone(&http_client);
        let current_hashes = Arc::clone(&current_hashes_arc);
        let buffer_filter = buffer_filter_owned.clone();
        let model = model_owned.clone();
        let mode = mode_owned.clone();
        let sys_prompt = sys_prompt_owned.clone();
        let prefix = prefix_owned.clone();
        let suffix = suffix_owned.clone();

        async move {
            process_query(
                &storage,
                embedder.as_ref().as_ref(),
                &http_client,
                &current_hashes,
                &query,
                top_k,
                threshold,
                &mode,
                rrf_k,
                buffer_filter.as_deref(),
                &model,
                sys_prompt.as_deref(),
                prefix.as_deref(),
                suffix.as_deref(),
                temperature,
                top_p,
                top_k_model,
                thinking,
                start_time,
            ).await
        }
    });

    let results: Vec<BatchQueryResult> = futures::stream::iter(task_futures)
        .buffer_unordered(10)
        .collect()
        .await;

    match format {
        OutputFormat::Json | OutputFormat::Ndjson | OutputFormat::Text => {
            // ask_batch always outputs JSON to stdout regardless of format to ensure machine parsability.
            Ok(serde_json::to_string_pretty(&results).unwrap_or_else(|_| "[]".to_string()))
        }
    }
}

async fn process_query(
    storage: &crate::storage::SqliteStorage,
    embedder: &dyn crate::embedding::Embedder,
    client: &reqwest::Client,
    current_hashes: &std::collections::HashMap<String, Option<String>>,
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
    start_time: std::time::Instant,
) -> BatchQueryResult {
    let thread_id = format!("{:?}", std::thread::current().id());
    eprintln!("[PROBE] [Start] Elapsed: {:.3}s | Thread: {} | Query: \"{}\"", start_time.elapsed().as_secs_f32(), thread_id, query);

    let params_hash = generate_params_hash(model, system_prompt, prompt_prefix, prompt_suffix, temperature, top_p, top_k_model, thinking);
    let exact_cache_key = generate_exact_cache_key(query, &params_hash);

    if let Ok(Some((_, cached_answer, prompt_tokens, candidates_tokens, total_tokens, deps))) = storage.get_cached_query(&exact_cache_key).await {
        if validate_cache_dependencies(&deps, current_hashes) {
            eprintln!("[PROBE] [Cache Hit] Serving exact cached RAG response for query: \"{}\"", query);
            return BatchQueryResult {
                query: query.to_string(),
                answer: cached_answer,
                usage: TokenUsage { prompt_tokens, candidates_tokens, total_tokens },
            };
        }
    }

    let query_embedding = match embedder.embed(query).await {
        Ok(e) => e,
        Err(err) => return error_result(query, format!("Embedding generation failed: {}", err)),
    };

    if let Ok(cached_queries) = storage.get_all_cached_queries().await {
        if let Some((score, hit)) = evaluate_semantic_hit(&query_embedding, &cached_queries, &params_hash, 0.96) {
            let (_, _, _, _, cached_answer, prompt_tokens, candidates_tokens, total_tokens, deps) = hit;
            if validate_cache_dependencies(deps, current_hashes) {
                eprintln!("[PROBE] [Semantic Cache Hit] Query matched past query (Similarity: {:.3})", score);
                return BatchQueryResult {
                    query: query.to_string(),
                    answer: cached_answer.clone(),
                    usage: TokenUsage { prompt_tokens: *prompt_tokens, candidates_tokens: *candidates_tokens, total_tokens: *total_tokens },
                };
            }
        }
    }

    let results = match fetch_context(storage, embedder, query, top_k, threshold, mode, rrf_k, buffer_filter).await {
        Ok(r) => r,
        Err(e) => return error_result(query, format!("Search execution failed: {}", e)),
    };

    if results.is_empty() {
        return error_result(query, "No matching snippets found.".to_string());
    }

    let context_str = format_context_snippets(&results);
    
    let api_key = match std::env::var("GOOGLE_API_KEY").or_else(|_| std::env::var("GEMINI_API_KEY")) {
        Ok(k) => k,
        Err(_) => return error_result(query, "API key not found. Please export GOOGLE_API_KEY or GEMINI_API_KEY.".to_string()),
    };

    let url = format!("https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}", model, api_key);
    let payload = build_gemini_payload(query, &context_str, model, system_prompt, prompt_prefix, prompt_suffix, temperature, top_p, top_k_model, thinking);

    let res = match client.post(&url).json(&payload).send().await {
        Ok(r) => r,
        Err(e) => return error_result(query, format!("Google API HTTP request failed: {}", e)),
    };

    let status = res.status();
    if !status.is_success() {
        let err_body = res.text().await.unwrap_or_default();
        return error_result(query, format!("Google API Error: HTTP {}\nResponse: {}", status, err_body));
    }

    let json_res: serde_json::Value = match res.json().await {
        Ok(j) => j,
        Err(e) => return error_result(query, format!("Failed to parse Google API response JSON: {}", e)),
    };

    let (text, usage) = match parse_gemini_response(&json_res) {
        Ok(res) => res,
        Err(e) => return error_result(query, e.to_string()),
    };

    let mut dependency_hashes = std::collections::HashMap::new();
    for r in &results {
        if let Some(ref path) = r.file_path {
            if let Some(hash) = current_hashes.get(path) {
                dependency_hashes.insert(path.clone(), hash.clone());
            }
        }
    }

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

    eprintln!("[PROBE] [Finish] Elapsed: {:.3}s | Thread: {}", start_time.elapsed().as_secs_f32(), thread_id);

    BatchQueryResult {
        query: query.to_string(),
        answer: text,
        usage: BatchTokenUsage {
            prompt_tokens: usage.prompt_tokens,
            candidates_tokens: usage.candidates_tokens,
            total_tokens: usage.total_tokens,
        },
    }
}

fn error_result(query: &str, error: String) -> BatchQueryResult {
    BatchQueryResult {
        query: query.to_string(),
        answer: format!("Error: {}", error),
        usage: TokenUsage {
            prompt_tokens: 0,
            candidates_tokens: 0,
            total_tokens: 0,
        },
    }
}




/// Pure function to validate and prepare the input configuration for ask_batch

// --- Pure Functions ---

use self::types::{
    PrepareAskBatchConfigInput, PrepareAskBatchConfigOutput,
    FormatAskBatchOutputInput, FormatAskBatchOutputResult,
};

/// Pure function to validate and prepare the input configuration for ask_batch
pub fn prepare_ask_batch_config(input: PrepareAskBatchConfigInput) -> std::result::Result<PrepareAskBatchConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareAskBatchConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareAskBatchConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for ask_batch
pub fn format_ask_batch_output(input: FormatAskBatchOutputInput) -> FormatAskBatchOutputResult {
    if input.success {
        FormatAskBatchOutputResult {
            output_message: format!("AskBatch completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatAskBatchOutputResult {
            output_message: format!("AskBatch failed to process items."),
        }
    }
}
