pub mod types;
#[cfg(test)]
pub mod tests;

use std::path::Path;
use crate::error::{CommandError, Result, OpencodeConfigError, StorageError};
use crate::storage::{SqliteStorage, Storage};
use crate::embedding::create_embedder;
use crate::cli::commands::{resolve_buffer, resolve_repo_root, resolve_repo_root as resolve_repo_root_helper, format_search_results};
use crate::cli::output::OutputFormat;
use crate::search::{SearchConfig, SearchResult, hybrid_search};

use self::types::{
    PrepareSearchConfigInput, PrepareSearchConfigOutput,
    FormatSearchOutputInput, FormatSearchOutputResult,
};

/// Pure function to validate and prepare the input configuration for search
pub fn prepare_search_config(input: PrepareSearchConfigInput) -> std::result::Result<PrepareSearchConfigOutput, OpencodeConfigError> {
    if input.query.trim().is_empty() {
        return Err(OpencodeConfigError::EmptyWhitespace);
    }
    Ok(PrepareSearchConfigOutput {
        query: input.query.trim().to_string(),
        top_k: input.top_k,
        max_chunks_per_file: input.max_chunks_per_file,
        threshold: input.threshold,
        mode: input.mode,
        rrf_k: input.rrf_k,
        buffer: input.buffer,
        preview: input.preview,
        preview_len: input.preview_len,
        paths_only: input.paths_only,
        explore_ast: input.explore_ast,
        explore_depth: input.explore_depth,
        explore_raw: input.explore_raw,
    })
}

/// Pure function to format the output data for search
pub fn format_search_output(input: FormatSearchOutputInput) -> FormatSearchOutputResult {
    FormatSearchOutputResult {
        output_message: format_search_results(
            &input.results,
            &input.query,
            &input.mode,
            input.format,
            input.top_k,
            input.max_chunks_per_file,
            input.paths_only,
        ),
    }
}

/// Relocated async execution handler for search
pub async fn cmd_search(
    db_path: &Path,
    config: PrepareSearchConfigOutput,
    format: OutputFormat,
) -> Result<String> {
    let storage = SqliteStorage::open(db_path).await?;
    let embedder = create_embedder(true)?;

    // Determine search mode
    let (use_semantic, use_bm25) = match config.mode.to_lowercase().as_str() {
        "semantic" => (true, false),
        "bm25" => (false, true),
        _ => (true, true), // hybrid is default
    };

    let search_config = SearchConfig::new()
        .with_top_k(config.top_k * 50) 
        .with_threshold(config.threshold)
        .with_rrf_k(config.rrf_k)
        .with_semantic(use_semantic)
        .with_bm25(use_bm25);

    // If buffer filter is specified, validate it exists
    let buffer_id = if let Some(ref identifier) = config.buffer {
        let buffer = resolve_buffer(&storage, identifier).await?;
        buffer.id
    } else {
        None
    };

    let results = hybrid_search(&storage, embedder.as_ref(), &config.query, &search_config).await?;

    // Filter by buffer if specified
    let mut results: Vec<SearchResult> = if let Some(bid) = buffer_id {
        let buffer_chunks: std::collections::HashSet<i64> = storage
            .get_chunks(bid).await?
            .iter()
            .filter_map(|c| c.id)
            .collect();
        results
            .into_iter()
            .filter(|r| buffer_chunks.contains(&r.chunk_id))
            .collect()
    } else {
        results
    };

    if config.explore_ast {
        let mut seen = std::collections::HashSet::new();
        let mut unique_paths = Vec::new();
        for r in &results {
            if let Some(ref path) = r.file_path {
                if seen.insert(path.clone()) {
                    unique_paths.push(path.clone());
                }
            }
        }
        unique_paths.truncate(config.top_k);

        let repo_root = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        let mut dependents_map = std::collections::HashMap::new();
        if let Ok(mut stmt) = storage.conn.prepare("SELECT DISTINCT source_path, dependents FROM buffers WHERE dependents IS NOT NULL").await {
            if let Ok(mut rows) = stmt.query(libsql::params![]).await {
                while let Ok(Some(row)) = rows.next().await {
                    if let (Ok(Some(path)), Ok(Some(deps_str))) = (row.get::<Option<String>>(0), row.get::<Option<String>>(1)) {
                        if let Ok(deps) = serde_json::from_str::<Vec<String>>(&deps_str) {
                            dependents_map.insert(path, deps);
                        }
                    }
                }
            }
        }

        let explore_results = crate::ast_explorer::walker::walk_and_extract(
            &unique_paths,
            config.explore_depth,
            config.explore_raw,
            false,
            &dependents_map,
            &repo_root,
        );

        return match format {
            OutputFormat::Text => Ok(format!(
                "<context_map query=\"{}\" explore_depth=\"{}\">\n{}\n</context_map>\n",
                config.query, config.explore_depth, explore_results.join("\n")
            )),
            OutputFormat::Json | OutputFormat::Ndjson => {
                let json = serde_json::json!({
                    "query": config.query,
                    "explore_depth": config.explore_depth,
                    "context_map": explore_results
                });
                Ok(serde_json::to_string_pretty(&json).unwrap_or_default())
            }
        };
    }

    // Populate content previews if requested
    if config.preview && !config.paths_only {
        crate::search::populate_previews(&storage, &mut results, config.preview_len).await?;
    }

    let output_input = FormatSearchOutputInput {
        results,
        query: config.query,
        mode: config.mode,
        format,
        top_k: config.top_k,
        max_chunks_per_file: config.max_chunks_per_file,
        paths_only: config.paths_only,
    };
    Ok(format_search_output(output_input).output_message)
}
