pub mod types;
#[cfg(test)]
pub mod tests;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use futures::StreamExt;
use ignore::WalkBuilder;

use crate::error::{CommandError, Result};
use crate::io::read_file;

use crate::error::OpencodeConfigError;
use self::types::{FileExplorationResult, TokenUsage};

/// Explores a directory recursively, scanning files and explaining them in parallel batches of 10.
///
/// # Errors
///
/// Returns an error if directory traversal or file reading fails, or if Google API fails.
pub async fn cmd_explore_dir(
    dir: &Path,
    ignore: &str,
    extensions: &str,
    model: &str,
    system_prompt: Option<&str>,
    prompt_prefix: Option<&str>,
    prompt_suffix: Option<&str>,
    temperature: Option<f32>,
    top_p: Option<f32>,
    top_k_model: Option<u32>,
    thinking: bool,
    _format: crate::cli::output::OutputFormat,
) -> Result<String> {
    let start_time = std::time::Instant::now();

    // 1. Traverse and discover qualifying files
    let mut walker = WalkBuilder::new(dir);
    walker.hidden(false); // let ignore patterns handle hidden folders

    let ignores: Vec<&str> = ignore.split(',').map(|s| s.trim()).collect();
    let exts: Vec<&str> = extensions.split(',').map(|s| s.trim()).collect();

    let mut file_paths = Vec::new();

    for result in walker.build() {
        if let Ok(entry) = result {
            if entry.file_type().map_or(false, |ft| ft.is_file()) {
                let path = entry.path();
                
                // Check ignore list
                let mut should_ignore = false;
                for component in path.components() {
                    if let Some(comp_str) = component.as_os_str().to_str() {
                        if ignores.contains(&comp_str) {
                            should_ignore = true;
                            break;
                        }
                    }
                }
                
                if should_ignore { continue; }

                // Check extension
                if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    if exts.contains(&ext) {
                        file_paths.push(path.to_path_buf());
                    }
                }
            }
        }
    }

    if file_paths.is_empty() {
        return Ok("[]".to_string());
    }

    eprintln!(
        "[PROBE] [Explore] Discovered {} qualifying files inside {}",
        file_paths.len(),
        dir.display()
    );

    // Initialize shared client
    let http_client = Arc::new(reqwest::Client::new());

    // 2. Split file paths into batches of exactly 10 items (Google API limit safety)
    let batches: Vec<Vec<PathBuf>> = file_paths
        .chunks(10)
        .map(|chunk| chunk.to_vec())
        .collect();

    let mut all_results = Vec::with_capacity(file_paths.len());

    let sys_prompt_owned = system_prompt.map(std::string::ToString::to_string);
    let prefix_owned = prompt_prefix.map(std::string::ToString::to_string);
    let suffix_owned = prompt_suffix.map(std::string::ToString::to_string);
    let model_owned = model.to_string();

    // 3. Process each batch of 10 in parallel
    for (batch_idx, batch) in batches.into_iter().enumerate() {
        eprintln!(
            "[PROBE] [Batch] Processing batch {}/10...",
            batch_idx + 1
        );

        let task_futures = batch.into_iter().map(|file_path| {
            let http_client = Arc::clone(&http_client);
            let model = model_owned.clone();
            let sys_prompt = sys_prompt_owned.clone();
            let prefix = prefix_owned.clone();
            let suffix = suffix_owned.clone();

            async move {
                explain_single_file(
                    &http_client,
                    &file_path,
                    &model,
                    sys_prompt.as_deref(),
                    prefix.as_deref(),
                    suffix.as_deref(),
                    temperature,
                    top_p,
                    top_k_model,
                    thinking,
                    start_time,
                )
                .await
            }
        });

        // Run this batch of 10 concurrently
        let batch_results: Vec<FileExplorationResult> = futures::stream::iter(task_futures)
            .buffer_unordered(10)
            .collect()
            .await;

        all_results.extend(batch_results);

        // Gentle sleep between batches to fully guarantee we avoid rate limit spikes on large folders
        if batch_idx > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        }
    }

    // Output formatted JSON array
    let output_json = serde_json::to_string_pretty(&all_results).map_err(|e| {
        crate::Error::Command(CommandError::ExecutionFailed(format!(
            "Failed to serialize directory exploration results: {}", e
        )))
    })?;

    Ok(output_json)
}

/// Asynchronously reads a single file and queries Gemini to explain its contents.
async fn explain_single_file(
    client: &reqwest::Client,
    file_path: &Path,
    model: &str,
    system_prompt: Option<&str>,
    prompt_prefix: Option<&str>,
    prompt_suffix: Option<&str>,
    temperature: Option<f32>,
    top_p: Option<f32>,
    top_k_model: Option<u32>,
    thinking: bool,
    start_time: std::time::Instant,
) -> FileExplorationResult {
    let file_str = file_path.to_string_lossy().to_string();
    let thread_id = format!("{:?}", std::thread::current().id());

    eprintln!(
        "[PROBE] [Start] Elapsed: {:.3}s | Thread: {} | File: \"{}\"",
        start_time.elapsed().as_secs_f32(),
        thread_id,
        file_str
    );

    // Read the file contents
    let content = match read_file(file_path) {
        Ok(c) => c,
        Err(e) => return error_result(&file_str, format!("Failed to read file: {}", e)),
    };

    // Retrieve API key from environment
    let api_key = match std::env::var("GOOGLE_API_KEY").or_else(|_| std::env::var("GEMINI_API_KEY")) {
        Ok(k) => k,
        Err(_) => return error_result(&file_str, "API key not found. Please export GOOGLE_API_KEY or GEMINI_API_KEY.".to_string()),
    };

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        model, api_key
    );

    let sys_prompt = system_prompt.unwrap_or(
        "You are a senior software architect and engineer. Analyze the provided source code file and explain exactly what its purpose and core functions are in 2-3 sentences. Highlight design patterns, structural roles, or key classes inside the file using markdown formatting."
    );

    let prefix = prompt_prefix.unwrap_or_default();
    let suffix = prompt_suffix.unwrap_or_default();

    let full_prompt = format!(
        "{}\n\nAnalyzing source file: {}\n\nSource Code:\n```\n{}\n```\n\n{}\n\nProvide the architectural explanation now:",
        prefix,
        file_str,
        content,
        suffix
    );

    // Build generationConfig
    let mut generation_config = serde_json::json!({});
    if let Some(t) = temperature {
        generation_config["temperature"] = serde_json::json!(t);
    }
    if let Some(p) = top_p {
        generation_config["topP"] = serde_json::json!(p);
    }
    if let Some(k) = top_k_model {
        generation_config["topK"] = serde_json::json!(k);
    }
    if thinking {
        generation_config["thinkingConfig"] = serde_json::json!({
            "thinkingBudgetTokens": 1024
        });
    }

    let payload = serde_json::json!({
        "contents": [{
            "parts": [{
                "text": full_prompt
            }]
        }],
        "systemInstruction": {
            "parts": [{
                "text": sys_prompt
            }]
        },
        "generationConfig": generation_config
    });

    let res = match client.post(&url).json(&payload).send().await {
        Ok(r) => r,
        Err(e) => return error_result(&file_str, format!("Google API HTTP request failed: {}", e)),
    };

    let status = res.status();
    if !status.is_success() {
        let err_body = res.text().await.unwrap_or_default();
        return error_result(&file_str, format!("Google API Error: HTTP {}\nResponse: {}", status, err_body));
    }

    let json_res: serde_json::Value = match res.json().await {
        Ok(j) => j,
        Err(e) => return error_result_json_parse(&file_str, e),
    };

    // Safely extract the generated content text from the Gemini response structure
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

    let final_res = if let Some(text) = response_text {
        // Extract token usage metadata from the response JSON
        let prompt_tokens = json_res.get("usageMetadata").and_then(|u| u.get("promptTokenCount")).and_then(|t| t.as_i64()).unwrap_or(0);
        let candidate_tokens = json_res.get("usageMetadata").and_then(|u| u.get("candidatesTokenCount")).and_then(|t| t.as_i64()).unwrap_or(0);
        let total_tokens = json_res.get("usageMetadata").and_then(|u| u.get("totalTokenCount")).and_then(|t| t.as_i64()).unwrap_or(0);

        FileExplorationResult {
            file: file_str.clone(),
            explanation: text.to_string(),
            usage: TokenUsage {
                prompt_tokens,
                candidates_tokens: candidate_tokens,
                total_tokens,
            },
        }
    } else {
        error_result(&file_str, format!("Unexpected response layout from Gemini API: {:?}", json_res))
    };

    eprintln!(
        "[PROBE] [Finish] Elapsed: {:.3}s | Thread: {} | File: \"{}\"",
        start_time.elapsed().as_secs_f32(),
        thread_id,
        file_str
    );

    final_res
}

fn error_result(file: &str, error: String) -> FileExplorationResult {
    FileExplorationResult {
        file: file.to_string(),
        explanation: format!("Error: {}", error),
        usage: TokenUsage {
            prompt_tokens: 0,
            candidates_tokens: 0,
            total_tokens: 0,
        },
    }
}

fn error_result_json_parse(file: &str, err: reqwest::Error) -> FileExplorationResult {
    error_result(file, format!("Failed to parse Google API response JSON: {}", err))
}




/// Pure function to validate and prepare the input configuration for explore_dir

// --- Pure Functions ---

use self::types::{
    PrepareExploreDirConfigInput, PrepareExploreDirConfigOutput,
    FormatExploreDirOutputInput, FormatExploreDirOutputResult,
};

/// Pure function to validate and prepare the input configuration for explore_dir
pub fn prepare_explore_dir_config(input: PrepareExploreDirConfigInput) -> std::result::Result<PrepareExploreDirConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareExploreDirConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareExploreDirConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for explore_dir
pub fn format_explore_dir_output(input: FormatExploreDirOutputInput) -> FormatExploreDirOutputResult {
    if input.success {
        FormatExploreDirOutputResult {
            output_message: format!("ExploreDir completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatExploreDirOutputResult {
            output_message: format!("ExploreDir failed to process items."),
        }
    }
}
