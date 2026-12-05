//! CLI command implementations.
//!
//! Contains the business logic for each CLI command.

// Allow style choices for clarity
#![allow(clippy::format_push_string)]
#![allow(clippy::uninlined_format_args)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::option_if_let_else)]
#![allow(clippy::manual_div_ceil)]
#![allow(clippy::redundant_closure_for_method_calls)]
#![allow(clippy::if_not_else)]

use crate::chunking::{ChunkerMetadata, create_chunker};
use crate::cli::output::{
    GrepMatch, OutputFormat, format_buffer, format_buffer_list, format_chunk_indices,
    format_grep_matches, format_peek, format_status, format_write_chunks_result,
};
use crate::cli::parser::{ChunkCommands, Cli, Commands};
use crate::core::{Buffer, Context, ContextValue};
use crate::embedding::create_embedder;
use crate::error::{CommandError, Result, StorageError};
use crate::io::{read_file, write_file};
use crate::search::{SearchConfig, SearchResult, embed_buffer_chunks, hybrid_search};
use crate::storage::{SqliteStorage, Storage};
use regex::RegexBuilder;
use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write as IoWrite};

/// Executes the CLI command.
///
/// # Arguments
///
/// * `cli` - Parsed CLI arguments.
///
/// # Returns
///
/// Result with output string on success.
///
/// # Errors
///
/// Returns an error if the command fails to execute.
#[allow(clippy::too_many_lines)]
pub async fn execute(cli: &Cli) -> Result<String> {
    let format = OutputFormat::parse(&cli.format);
    let db_path = cli.get_db_path();

    match &cli.command {
        Commands::AgentFs { command } => cmd_agentfs(command, format).await,
        Commands::Init { force, dimensions } => cmd_init(&db_path, *force, *dimensions, format).await,
        Commands::Explore { files, depth, raw, dependencies_only } => {
            let repo_root = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
            
            let mut dependents_map = std::collections::HashMap::new();
            if let Ok(storage) = open_storage(&db_path).await {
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
            }

            let final_results = crate::ast_explorer::walker::walk_and_extract(
                files,
                *depth,
                *raw,
                *dependencies_only,
                &dependents_map,
                &repo_root,
            );
            match format {
                OutputFormat::Text => Ok(format!("<context_map>\n{}\n</context_map>\n", final_results.join("\n"))),
                OutputFormat::Json | OutputFormat::Ndjson => {
                    let json = serde_json::json!({ "context_map": final_results });
                    Ok(serde_json::to_string_pretty(&json).unwrap_or_default())
                }
            }
        },
        Commands::UpdateWorkspace {
            dirs,
            ignore,
            extensions,
            embed,
        } => {
            let mut storage = open_storage(&db_path).await?;
            let embedder_box = if *embed { Some(create_embedder(false)?) } else { None };
            let embedder_ref = embedder_box.as_deref();
            
            let stats = crate::core::indexer::index_directory(
                &mut storage,
                embedder_ref,
                dirs,
                ignore,
                extensions,
                *embed,
                false // force_rebuild = false (Safe Incremental Update)
            ).await?;

            match format {
                OutputFormat::Text => Ok(format!(
                    "Workspace Update Complete!\n- {} Files Added\n- {} Files Updated\n- {} Files Skipped (Hashes matched)\nGenerated {} new chunk embeddings.\n",
                    stats.files_added, stats.files_updated, stats.files_skipped, stats.total_chunks_embedded
                )),
                OutputFormat::Json | OutputFormat::Ndjson => {
                    let json = serde_json::json!({
                        "files_added": stats.files_added,
                        "files_updated": stats.files_updated,
                        "files_skipped": stats.files_skipped,
                        "total_embedded": stats.total_chunks_embedded
                    });
                    Ok(serde_json::to_string_pretty(&json).unwrap_or_default())
                }
            }
        },
        Commands::RebuildWorkspace {
            dirs,
            ignore,
            extensions,
            force,
        } => {
            if !force {
                return Err(crate::error::Error::Config {
                    message: "You must provide --force to execute a full repository rebuild.".to_string(),
                });
            }

            let mut storage = open_storage(&db_path).await?;
            let embedder_box = Some(create_embedder(false)?);
            let embedder_ref = embedder_box.as_deref();
            
            let stats = crate::core::indexer::index_directory(
                &mut storage,
                embedder_ref,
                dirs,
                ignore,
                extensions,
                false, // embed = true (Always embed full rebuild)
                true // force_rebuild = true (Dangerous Full Rebuild)
            ).await?;

            match format {
                OutputFormat::Text => Ok(format!(
                    "Workspace Rebuild Complete!\n- {} Files Added\n- {} Files Updated\n- {} Files Skipped\nGenerated {} new chunk embeddings.\n",
                    stats.files_added, stats.files_updated, stats.files_skipped, stats.total_chunks_embedded
                )),
                OutputFormat::Json | OutputFormat::Ndjson => {
                    let json = serde_json::json!({
                        "files_added": stats.files_added,
                        "files_updated": stats.files_updated,
                        "files_skipped": stats.files_skipped,
                        "total_embedded": stats.total_chunks_embedded
                    });
                    Ok(serde_json::to_string_pretty(&json).unwrap_or_default())
                }
            }
        },
        Commands::Locate { pattern } => {
            let input = crate::cli::commands::retrieval::locate::types::PrepareLocateConfigInput {
                pattern: pattern.clone(),
            };
            let config = crate::cli::commands::retrieval::locate::prepare_locate_config(input)?;
            crate::cli::commands::retrieval::locate::cmd_locate(&db_path, config, format).await
        },
        Commands::Query {
            ingest,
            tree_query,
            ignore,
            extensions,
            sql,
        } => {
            cmd_query(&db_path, ingest.as_deref(), tree_query.as_deref(), ignore, extensions, sql, format).await
        },
        Commands::Tree { command } => {
            cmd_tree(command, format).await
        },
        Commands::Obsidian { command } => {
            cmd_obsidian(command, format).await
        },
        Commands::Status => cmd_status(&db_path, format).await,
        Commands::Reset { yes } => cmd_reset(&db_path, *yes, format).await,
        Commands::Load {
            file,
            name,
            chunker,
            chunk_size,
            overlap,
        } => {
            let input = crate::cli::commands::search_index::load::types::PrepareLoadConfigInput {
                file_path: file.clone(),
                name: name.clone(),
                chunker_strategy: chunker.clone(),
                chunk_size: *chunk_size,
                overlap: *overlap,
            };
            let config = crate::cli::commands::search_index::load::prepare_load_config(input)?;
            crate::cli::commands::search_index::load::cmd_load(&db_path, config, format).await
        },
        Commands::ListBuffers => {
            let input = crate::cli::commands::search_index::list_buffers::types::PrepareListBuffersConfigInput {};
            let config = crate::cli::commands::search_index::list_buffers::prepare_list_buffers_config(input)?;
            crate::cli::commands::search_index::list_buffers::cmd_list_buffers(&db_path, config, format).await
        },
        Commands::ShowBuffer { buffer, chunks } => {
            let input = crate::cli::commands::search_index::show_buffer::types::PrepareShowBufferConfigInput {
                identifier: buffer.clone(),
                chunks: *chunks,
            };
            let config = crate::cli::commands::search_index::show_buffer::prepare_show_buffer_config(input)?;
            crate::cli::commands::search_index::show_buffer::cmd_show_buffer(&db_path, config, format).await
        }
        Commands::DeleteBuffer { buffer, yes } => {
            let input = crate::cli::commands::search_index::delete_buffer::types::PrepareDeleteBufferConfigInput {
                identifier: buffer.clone(),
                yes: *yes,
            };
            let config = crate::cli::commands::search_index::delete_buffer::prepare_delete_buffer_config(input)?;
            crate::cli::commands::search_index::delete_buffer::cmd_delete_buffer(&db_path, config, format).await
        },
        Commands::Peek { buffer, start, end } => {
            let input = crate::cli::commands::search_index::peek::types::PreparePeekConfigInput {
                identifier: buffer.clone(),
                start: *start,
                end: *end,
            };
            let config = crate::cli::commands::search_index::peek::prepare_peek_config(input)?;
            crate::cli::commands::search_index::peek::cmd_peek(&db_path, config, format).await
        },
        Commands::Grep {
            buffer,
            pattern,
            max_matches,
            window,
            ignore_case,
        } => {
            let input = crate::cli::commands::search_index::grep::types::PrepareGrepConfigInput {
                identifier: buffer.clone(),
                pattern: pattern.clone(),
                max_matches: *max_matches,
                window: *window,
                ignore_case: *ignore_case,
            };
            let config = crate::cli::commands::search_index::grep::prepare_grep_config(input)?;
            crate::cli::commands::search_index::grep::cmd_grep(&db_path, config, format).await
        },
        Commands::ChunkIndices {
            buffer,
            chunk_size,
            overlap,
        } => {
            let input = crate::cli::commands::search_index::chunk_indices::types::PrepareChunkIndicesConfigInput {
                identifier: buffer.clone(),
                chunk_size: *chunk_size,
                overlap: *overlap,
            };
            let config = crate::cli::commands::search_index::chunk_indices::prepare_chunk_indices_config(input)?;
            crate::cli::commands::search_index::chunk_indices::cmd_chunk_indices(&db_path, config, format).await
        },
        Commands::WriteChunks {
            buffer,
            out_dir,
            chunk_size,
            overlap,
            prefix,
        } => {
            let input = crate::cli::commands::search_index::write_chunks::types::PrepareWriteChunksConfigInput {
                identifier: buffer.clone(),
                out_dir: out_dir.clone(),
                chunk_size: *chunk_size,
                overlap: *overlap,
                prefix: prefix.clone(),
            };
            let config = crate::cli::commands::search_index::write_chunks::prepare_write_chunks_config(input)?;
            crate::cli::commands::search_index::write_chunks::cmd_write_chunks(&db_path, config, format).await
        },
        Commands::AddBuffer { name, content } => {
            let input = crate::cli::commands::search_index::add_buffer::types::PrepareAddBufferConfigInput {
                name: name.clone(),
                content: content.clone(),
            };
            let config = crate::cli::commands::search_index::add_buffer::prepare_add_buffer_config(input)?;
            crate::cli::commands::search_index::add_buffer::cmd_add_buffer(&db_path, config, format).await
        }
        Commands::UpdateBuffer {
            buffer,
            content,
            embed,
            strategy,
            chunk_size,
            overlap,
        } => {
            let input = crate::cli::commands::search_index::update_buffer::types::PrepareUpdateBufferConfigInput {
                identifier: buffer.clone(),
                content: content.clone(),
                embed: *embed,
                strategy: strategy.clone(),
                chunk_size: *chunk_size,
                overlap: *overlap,
            };
            let config = crate::cli::commands::search_index::update_buffer::prepare_update_buffer_config(input)?;
            crate::cli::commands::search_index::update_buffer::cmd_update_buffer(&db_path, config, format).await
        },
        Commands::ExportBuffers { output, pretty } => {
            cmd_export_buffers(&db_path, output.as_deref(), *pretty, format).await
        }
        Commands::Variable {
            name,
            value,
            delete,
        } => cmd_variable(&db_path, name, value.as_deref(), *delete, format).await,
        Commands::Global {
            name,
            value,
            delete,
        } => cmd_global(&db_path, name, value.as_deref(), *delete, format).await,
        Commands::Search {
            query,
            top_k,
            max_chunks_per_file,
            threshold,
            mode,
            rrf_k,
            buffer,
            preview,
            preview_len,
            paths_only,
            explore_ast,
            explore_depth,
            explore_raw,
        } => {
            let input = crate::cli::commands::retrieval::search::types::PrepareSearchConfigInput {
                query: query.clone(),
                top_k: *top_k,
                max_chunks_per_file: *max_chunks_per_file,
                threshold: *threshold,
                mode: mode.clone(),
                rrf_k: *rrf_k,
                buffer: buffer.clone(),
                preview: *preview,
                preview_len: *preview_len,
                paths_only: *paths_only,
                explore_ast: *explore_ast,
                explore_depth: *explore_depth,
                explore_raw: *explore_raw,
            };
            let config = crate::cli::commands::retrieval::search::prepare_search_config(input)?;
            crate::cli::commands::retrieval::search::cmd_search(&db_path, config, format).await
        },
        Commands::Ask {
            query,
            top_k,
            max_chunks_per_file: _,
            threshold,
            mode,
            rrf_k,
            buffer,
            model,
            system_prompt,
            prompt_prefix,
            prompt_suffix,
            temperature,
            top_p,
            top_k_model,
            thinking,
        } => {
            crate::cli::commands::inference::ask::cmd_ask(
                &db_path,
                query,
                *top_k,
                *threshold,
                mode,
                *rrf_k,
                buffer.as_deref(),
                model,
                system_prompt.as_deref(),
                prompt_prefix.as_deref(),
                prompt_suffix.as_deref(),
                *temperature,
                *top_p,
                *top_k_model,
                *thinking,
                format,
            ).await
        }
        Commands::AskBatch {
            top_k,
            threshold,
            mode,
            rrf_k,
            buffer,
            model,
            system_prompt,
            prompt_prefix,
            prompt_suffix,
            temperature,
            top_p,
            top_k_model,
            thinking,
        } => crate::cli::commands::inference::ask_batch::cmd_ask_batch(
            &db_path,
            *top_k,
            *threshold,
            mode,
            *rrf_k,
            buffer.as_deref(),
            model,
            system_prompt.as_deref(),
            prompt_prefix.as_deref(),
            prompt_suffix.as_deref(),
            *temperature,
            *top_p,
            *top_k_model,
            *thinking,
            format,
        ).await,
        Commands::ExploreDir {
            dir,
            ignore,
            extensions,
            model,
            system_prompt,
            prompt_prefix,
            prompt_suffix,
            temperature,
            top_p,
            top_k_model,
            thinking,
        } => crate::cli::commands::inference::explore_dir::cmd_explore_dir(
            dir,
            ignore,
            extensions,
            model,
            system_prompt.as_deref(),
            prompt_prefix.as_deref(),
            prompt_suffix.as_deref(),
            *temperature,
            *top_p,
            *top_k_model,
            *thinking,
            format,
        ).await,
        Commands::Aggregate {
            buffer,
            min_relevance,
            group_by,
            sort_by,
            output_buffer,
        } => cmd_aggregate(
            &db_path,
            buffer.as_deref(),
            min_relevance,
            group_by,
            sort_by,
            output_buffer.as_deref(),
            format,
        ).await,
        Commands::Dispatch {
            buffer,
            batch_size,
            workers,
            query,
            mode,
            threshold,
        } => cmd_dispatch(
            &db_path,
            buffer,
            *batch_size,
            *workers,
            query.as_deref(),
            mode,
            *threshold,
            format,
        ).await,
        Commands::Chunk(chunk_cmd) => match chunk_cmd {
            ChunkCommands::Get { id, metadata } => cmd_chunk_get(&db_path, *id, *metadata, format).await,
            ChunkCommands::List {
                buffer,
                preview,
                preview_len,
            } => cmd_chunk_list(&db_path, buffer, *preview, *preview_len, format).await,
            ChunkCommands::Embed { buffer, force } => {
                cmd_chunk_embed(&db_path, buffer, *force, format).await
            }
            ChunkCommands::Status => cmd_chunk_status(&db_path, format).await,
        },
    }
}

/// Opens storage and ensures it's initialized and migrated.
pub async fn open_storage(db_path: &std::path::Path) -> Result<SqliteStorage> {
    let mut storage = SqliteStorage::open(db_path).await?;

    if !storage.is_initialized().await? {
        return Err(StorageError::NotInitialized.into());
    }

    // Auto-read on-disk dimensions to match the SQLite table column size perfectly
    if let Ok(Some(dims)) = storage.get_dimensions().await {
        storage.dimensions = dims;
    }

    // Automatically execute pending migrations (e.g., creating cache tables)
    storage.init().await?;

    Ok(storage)
}

/// Resolves a buffer identifier (ID or name) to a buffer.
pub async fn resolve_buffer(storage: &SqliteStorage, identifier: &str) -> Result<Buffer> {
    // Try as ID first
    if let Ok(id) = identifier.parse::<i64>()
        && let Some(buffer) = storage.get_buffer(id).await?
    {
        return Ok(buffer);
    }

    // Try as name
    if let Some(buffer) = storage.get_buffer_by_name(identifier).await? {
        return Ok(buffer);
    }

    Err(StorageError::BufferNotFound {
        identifier: identifier.to_string(),
    }
    .into())
}

// ==================== Command Implementations ====================

async fn cmd_init(db_path: &std::path::Path, force: bool, dimensions: usize, _format: OutputFormat) -> Result<String> {
    // Check if already exists
    if db_path.exists() && !force {
        return Err(CommandError::ExecutionFailed(
            "Database already exists. Use --force to reinitialize.".to_string(),
        )
        .into());
    }

    // Create parent directory if needed
    if let Some(parent) = db_path.parent()
        && !parent.exists()
    {
        std::fs::create_dir_all(parent).map_err(|e| {
            CommandError::ExecutionFailed(format!("Failed to create directory: {e}"))
        })?;
    }

    // If force, delete existing
    if force && db_path.exists() {
        std::fs::remove_file(db_path).map_err(|e| {
            CommandError::ExecutionFailed(format!("Failed to remove existing database: {e}"))
        })?;
    }

    let mut storage = SqliteStorage::open_with_dimensions(db_path, dimensions).await?;
    storage.init().await?;

    // Initialize empty context
    let context = Context::new();
    storage.save_context(&context).await?;

    Ok(format!(
        "Initialized CLI-Use database at: {}\n",
        db_path.display()
    ))
}

async fn cmd_status(db_path: &std::path::Path, format: OutputFormat) -> Result<String> {
    let storage = SqliteStorage::open(db_path).await?;
    let stats = storage.stats().await?;
    Ok(format_status(&stats, format))
}

async fn cmd_reset(db_path: &std::path::Path, yes: bool, format: OutputFormat) -> Result<String> {
    if !yes {
        return Err(
            CommandError::ExecutionFailed("Use --yes to confirm deletion.".to_string()).into(),
        );
    }

    let mut storage = open_storage(db_path).await?;
    storage.reset().await?;

    match format {
        OutputFormat::Text => Ok("CLI-Use state reset successfully.\n".to_string()),
        OutputFormat::Json | OutputFormat::Ndjson => {
            let json = serde_json::json!({
                "success": true,
                "message": "CLI-Use state reset successfully."
            });
            Ok(serde_json::to_string_pretty(&json).unwrap_or_default())
        }
    }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
struct AnalystFinding {
    chunk_id: i64,
    relevance: String,
    #[serde(default)]
    findings: Vec<String>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    follow_up: Vec<String>,
}

/// Relevance level for sorting.
fn relevance_order(relevance: &str) -> u8 {
    match relevance.to_lowercase().as_str() {
        "high" => 0,
        "medium" => 1,
        "low" => 2,
        "none" => 3,
        _ => 4,
    }
}

/// Check if relevance meets minimum threshold.
fn meets_relevance_threshold(relevance: &str, min_relevance: &str) -> bool {
    relevance_order(relevance) <= relevance_order(min_relevance)
}

async fn cmd_aggregate(
    db_path: &std::path::Path,
    buffer: Option<&str>,
    min_relevance: &str,
    group_by: &str,
    sort_by: &str,
    output_buffer: Option<&str>,
    format: OutputFormat,
) -> Result<String> {
    let mut storage = open_storage(db_path).await?;

    // Read findings from buffer or stdin
    let input = if let Some(buffer_name) = buffer {
        let buf = resolve_buffer(&storage, buffer_name).await?;
        buf.content
    } else {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf).map_err(|e| {
            CommandError::ExecutionFailed(format!("Failed to read from stdin: {e}"))
        })?;
        buf
    };

    // Parse findings
    let findings: Vec<AnalystFinding> = serde_json::from_str(&input)
        .map_err(|e| CommandError::ExecutionFailed(format!("Invalid JSON input: {e}")))?;

    // Filter by relevance
    let filtered: Vec<_> = findings
        .into_iter()
        .filter(|f| meets_relevance_threshold(&f.relevance, min_relevance))
        .collect();

    // Sort findings
    let mut sorted = filtered;
    match sort_by {
        "relevance" => sorted.sort_by_key(|f| relevance_order(&f.relevance)),
        "chunk_id" => sorted.sort_by_key(|f| f.chunk_id),
        "findings_count" => sorted.sort_by_key(|f| std::cmp::Reverse(f.findings.len())),
        _ => {}
    }

    // Group findings
    let grouped: std::collections::BTreeMap<String, Vec<&AnalystFinding>> = match group_by {
        "relevance" => {
            let mut map = std::collections::BTreeMap::new();
            for f in &sorted {
                map.entry(f.relevance.clone())
                    .or_insert_with(Vec::new)
                    .push(f);
            }
            map
        }
        "chunk_id" => {
            let mut map = std::collections::BTreeMap::new();
            for f in &sorted {
                map.entry(f.chunk_id.to_string())
                    .or_insert_with(Vec::new)
                    .push(f);
            }
            map
        }
        _ => {
            let mut map = std::collections::BTreeMap::new();
            map.insert("all".to_string(), sorted.iter().collect());
            map
        }
    };

    // Collect all unique findings (deduplicated)
    let mut all_findings: Vec<&str> = Vec::new();
    for f in &sorted {
        for finding in &f.findings {
            if !all_findings.contains(&finding.as_str()) {
                all_findings.push(finding);
            }
        }
    }

    // Build summary stats
    let total_findings = sorted.len();
    let high_count = sorted.iter().filter(|f| f.relevance == "high").count();
    let medium_count = sorted.iter().filter(|f| f.relevance == "medium").count();
    let low_count = sorted.iter().filter(|f| f.relevance == "low").count();
    let unique_findings_count = all_findings.len();

    // Store in output buffer if requested
    if let Some(out_name) = output_buffer {
        let output_content = serde_json::to_string_pretty(&sorted).unwrap_or_default();
        let out_buffer = Buffer::from_named(out_name.to_string(), output_content);
        storage.add_buffer(&out_buffer).await?;
    }

    match format {
        OutputFormat::Text => {
            let mut output = String::new();
            output.push_str(&format!("Aggregated {} analyst findings\n", total_findings));
            output.push_str(&format!(
                "Relevance: {} high, {} medium, {} low\n",
                high_count, medium_count, low_count
            ));
            output.push_str(&format!("Unique findings: {}\n\n", unique_findings_count));

            for (group, items) in &grouped {
                output.push_str(&format!("## {} ({} chunks)\n", group, items.len()));
                for f in items {
                    output.push_str(&format!("  Chunk {}: ", f.chunk_id));
                    if let Some(ref summary) = f.summary {
                        output.push_str(&truncate_str(summary, 80));
                    } else if !f.findings.is_empty() {
                        output.push_str(&truncate_str(&f.findings[0], 80));
                    }
                    output.push('\n');
                }
                output.push('\n');
            }

            if output_buffer.is_some() {
                output.push_str(&format!(
                    "Results stored in buffer '{}'\n",
                    output_buffer.unwrap_or("")
                ));
            }

            Ok(output)
        }
        OutputFormat::Json | OutputFormat::Ndjson => {
            let json = serde_json::json!({
                "summary": {
                    "total_findings": total_findings,
                    "high_relevance": high_count,
                    "medium_relevance": medium_count,
                    "low_relevance": low_count,
                    "unique_findings": unique_findings_count
                },
                "grouped": grouped,
                "findings": sorted,
                "all_findings_deduplicated": all_findings,
                "output_buffer": output_buffer
            });
            Ok(serde_json::to_string_pretty(&json).unwrap_or_default())
        }
    }
}

async fn cmd_export_buffers(
    db_path: &std::path::Path,
    output: Option<&std::path::Path>,
    _pretty: bool,
    _format: OutputFormat,
) -> Result<String> {
    let storage = SqliteStorage::open(db_path).await?;
    let content = storage.export_buffers().await?;

    if let Some(path) = output {
        write_file(path, &content)?;
        Ok(format!("Exported buffers to: {}\n", path.display()))
    } else {
        // Write to stdout
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        handle.write_all(content.as_bytes()).map_err(|e| {
            CommandError::ExecutionFailed(format!("Failed to write to stdout: {e}"))
        })?;
        Ok(String::new()) // Content already written
    }
}

async fn cmd_variable(
    db_path: &std::path::Path,
    name: &str,
    value: Option<&str>,
    delete: bool,
    format: OutputFormat,
) -> Result<String> {
    let mut storage = open_storage(db_path).await?;
    let mut context = storage.load_context().await?.unwrap_or_else(Context::new);

    if delete {
        context.remove_variable(name);
        storage.save_context(&context).await?;
        return Ok(format!("Deleted variable: {name}\n"));
    }

    if let Some(v) = value {
        context.set_variable(name.to_string(), ContextValue::String(v.to_string()));
        storage.save_context(&context).await?;
        Ok(format!("Set variable: {name} = {v}\n"))
    } else {
        context.get_variable(name).map_or_else(
            || Ok(format!("Variable '{name}' not found\n")),
            |v| match format {
                OutputFormat::Text => Ok(format!("{name} = {v:?}\n")),
                OutputFormat::Json | OutputFormat::Ndjson => {
                    Ok(serde_json::to_string_pretty(v).unwrap_or_default())
                }
            },
        )
    }
}

async fn cmd_global(
    db_path: &std::path::Path,
    name: &str,
    value: Option<&str>,
    delete: bool,
    format: OutputFormat,
) -> Result<String> {
    let mut storage = open_storage(db_path).await?;
    let mut context = storage.load_context().await?.unwrap_or_else(Context::new);

    if delete {
        context.remove_global(name);
        storage.save_context(&context).await?;
        return Ok(format!("Deleted global: {name}\n"));
    }

    if let Some(v) = value {
        context.set_global(name.to_string(), ContextValue::String(v.to_string()));
        storage.save_context(&context).await?;
        Ok(format!("Set global: {name} = {v}\n"))
    } else {
        context.get_global(name).map_or_else(
            || Ok(format!("Global '{name}' not found\n")),
            |v| match format {
                OutputFormat::Text => Ok(format!("{name} = {v:?}\n")),
                OutputFormat::Json | OutputFormat::Ndjson => {
                    Ok(serde_json::to_string_pretty(v).unwrap_or_default())
                }
            },
        )
    }
}

// ==================== Dispatch Command ====================

#[allow(clippy::too_many_arguments)]
async fn cmd_dispatch(
    db_path: &std::path::Path,
    identifier: &str,
    batch_size: usize,
    workers: Option<usize>,
    query: Option<&str>,
    mode: &str,
    threshold: f32,
    format: OutputFormat,
) -> Result<String> {
    let storage = SqliteStorage::open(db_path).await?;
    let buffer = resolve_buffer(&storage, identifier).await?;
    let buffer_id = buffer.id.unwrap_or(0);
    let buffer_name = buffer.name.unwrap_or_else(|| buffer_id.to_string());

    // Get all chunks for this buffer
    let chunks = storage.get_chunks(buffer_id).await?;

    if chunks.is_empty() {
        return Ok(format!("No chunks found in buffer '{}'\n", buffer_name));
    }

    // Get chunk IDs, optionally filtered by search query
    let chunk_ids: Vec<i64> = if let Some(query_str) = query {
        // Filter chunks by search relevance
        let embedder = create_embedder(true)?;
        let (use_semantic, use_bm25) = match mode.to_lowercase().as_str() {
            "semantic" => (true, false),
            "bm25" => (false, true),
            _ => (true, true),
        };

        let config = SearchConfig::new()
            .with_top_k(chunks.len()) // Get all matches
            .with_threshold(threshold)
            .with_semantic(use_semantic)
            .with_bm25(use_bm25);

        let results = hybrid_search(&storage, embedder.as_ref(), query_str, &config).await?;

        // Filter to only chunks from this buffer
        let buffer_chunk_ids: std::collections::HashSet<i64> =
            chunks.iter().filter_map(|c| c.id).collect();

        results
            .into_iter()
            .filter(|r| buffer_chunk_ids.contains(&r.chunk_id))
            .map(|r| r.chunk_id)
            .collect()
    } else {
        chunks.iter().filter_map(|c| c.id).collect()
    };

    if chunk_ids.is_empty() {
        return Ok(format!(
            "No matching chunks found in buffer '{}' for query\n",
            buffer_name
        ));
    }

    // Calculate batch assignments
    let effective_batch_size = if let Some(num_workers) = workers {
        // Divide chunks evenly among workers
        (chunk_ids.len() + num_workers - 1) / num_workers
    } else {
        batch_size
    };

    // Create batches
    let batches: Vec<Vec<i64>> = chunk_ids
        .chunks(effective_batch_size)
        .map(|chunk| chunk.to_vec())
        .collect();

    match format {
        OutputFormat::Text => {
            let mut output = String::new();
            let _ = writeln!(
                output,
                "Dispatch plan for buffer '{}' ({} chunks -> {} batches):\n",
                buffer_name,
                chunk_ids.len(),
                batches.len()
            );

            for (i, batch) in batches.iter().enumerate() {
                let _ = writeln!(
                    output,
                    "Batch {}: {} chunks (IDs: {})",
                    i,
                    batch.len(),
                    batch
                        .iter()
                        .take(5)
                        .map(|id| id.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                        + if batch.len() > 5 { ", ..." } else { "" }
                );
            }

            output
                .push_str("\nUsage: Feed each batch to a subagent with 'agent-search chunk get <id>'\n");
            Ok(output)
        }
        OutputFormat::Json | OutputFormat::Ndjson => {
            let json = serde_json::json!({
                "buffer_id": buffer_id,
                "buffer_name": buffer_name,
                "total_chunks": chunk_ids.len(),
                "batch_count": batches.len(),
                "batch_size": effective_batch_size,
                "query_filter": query,
                "batches": batches.iter().enumerate().map(|(i, batch)| {
                    serde_json::json!({
                        "batch_index": i,
                        "chunk_count": batch.len(),
                        "chunk_ids": batch
                    })
                }).collect::<Vec<_>>()
            });
            Ok(serde_json::to_string_pretty(&json).unwrap_or_default())
        }
    }
}

// ==================== Search Commands ====================

async fn cmd_query(
    _db_path: &std::path::Path,
    ingest_path: Option<&str>,
    tree_query: Option<&str>,
    ignore_list: &str,
    extensions_list: &str,
    sql: &str,
    format: OutputFormat,
) -> Result<String> {
    use rayon::prelude::*;
    use std::fs;

    // 1. Resolve session_id natively inside the Rust binary using opencode-sdk!
    let session_id = if let Ok(client) = opencode_sdk::ClientBuilder::new().build() {
        if let Ok(sessions) = client.sessions().list().await {
            sessions.first().map(|s| s.id.clone()).unwrap_or_else(|| "default-session".to_string())
        } else {
            "default-session".to_string()
        }
    } else {
        "default-session".to_string()
    };
    let session_db_path = std::path::PathBuf::from(format!("/tmp/opencode-session-{}.sqlite", session_id));

    // Initialize DB and run the specialized session-bound schema (no vectors)
    let storage = SqliteStorage::open(&session_db_path).await?;
    storage.conn.execute_batch(crate::storage::schema::SESSION_SCHEMA_SQL).await
        .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

    // 2. Discover files via Tree Query if provided
    let mut files = Vec::new();
    let repo_root = resolve_repo_root();

    if let Some(t_query) = tree_query {
        let tree_db = get_tree_db_path();
        if tree_db.exists() {
            let tree_storage = SqliteStorage::open(&tree_db).await?;
            let mut tree_stmt = tree_storage.conn.prepare(t_query).await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
            let mut tree_rows = tree_stmt.query(()).await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

            while let Some(row) = tree_rows.next().await.map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
                if let Ok(Some(path_str)) = row.get::<Option<String>>(0) {
                    let p = std::path::PathBuf::from(&path_str);
                    let abs_path = if p.is_absolute() { p } else { repo_root.join(p) };
                    if abs_path.is_file() {
                        files.push(abs_path);
                    }
                }
            }
        }
    }

    // 3. JIT Ingestion
    if let Some(path_str) = ingest_path {
        let ingest_dir = std::path::PathBuf::from(path_str);
        if ingest_dir.exists() {
            let ignore_dirs: Vec<&str> = ignore_list.split(',').collect();
            let extensions: Vec<&str> = extensions_list.split(',').collect();
            
            if ingest_dir.is_file() {
                files.push(ingest_dir);
            } else {
                let walker = ignore::WalkBuilder::new(&ingest_dir)
                    .hidden(true)
                    .git_ignore(true)
                    .build();

                for result in walker {
                    if let Ok(entry) = result {
                        if entry.file_type().map_or(false, |ft| ft.is_file()) {
                            let p = entry.path();
                            let should_ignore = ignore_dirs.iter().any(|d| p.components().any(|c| c.as_os_str() == *d));
                            if should_ignore {
                                continue;
                            }
                            if let Some(ext) = p.extension() {
                                let ext_str = ext.to_string_lossy();
                                if extensions.contains(&ext_str.as_ref()) {
                                    files.push(p.to_path_buf());
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Deduplicate discovered files
    files.sort();
    files.dedup();

    if !files.is_empty() {
            // Rayon parallel AST parsing & dependency resolution
            let parsed_results: Vec<(String, String, Vec<String>, Vec<(String, i64, i64, i64, i64, i64)>, String, Vec<String>, Vec<String>)> = files.par_iter().filter_map(|file_path| {
                let source = fs::read_to_string(file_path).ok()?;
                let analysis = crate::ast_explorer::extractor::extract_signatures_and_imports(file_path, &source);
                let rel_path = file_path.strip_prefix(&repo_root).unwrap_or(file_path).to_string_lossy().to_string();
                
                let mut deps = Vec::new();
                for imp in &analysis.imports {
                    if let Some(resolved) = crate::ast_explorer::resolver::resolve_import(&file_path.to_string_lossy(), imp, &repo_root) {
                        if let Ok(canon) = fs::canonicalize(resolved) {
                            let rel_dep = canon.strip_prefix(&repo_root).unwrap_or(&canon).to_string_lossy().to_string();
                            deps.push(rel_dep);
                        }
                    }
                }

                // Chunking text into chunks of 50 lines for high performance BM25 with exact metadata
                let mut chunk_contents = Vec::new();
                let mut line_byte_offsets = Vec::new();
                let mut offset = 0;
                for line in source.lines() {
                    line_byte_offsets.push(offset);
                    offset += line.len() + 1;
                }
                
                let lines: Vec<&str> = source.lines().collect();
                for (idx, chunk) in lines.chunks(50).enumerate() {
                    let chunk_text = chunk.join("\n");
                    let chunk_lines_count = chunk.len();
                    
                    let line_start = idx * 50;
                    let line_end = line_start + chunk_lines_count - 1;
                    
                    let byte_start = line_byte_offsets.get(line_start).cloned().unwrap_or(0);
                    let last_line_idx = line_end;
                    let last_line_start = line_byte_offsets.get(last_line_idx).cloned().unwrap_or(byte_start);
                    let last_line_len = chunk.last().map(|l| l.len()).unwrap_or(0);
                    let byte_end = last_line_start + last_line_len;
                    
                    let token_count = (chunk_text.len() / 4).max(1);
                    
                    chunk_contents.push((
                        chunk_text,
                        byte_start as i64,
                        byte_end as i64,
                        (line_start + 1) as i64,
                        (line_end + 1) as i64,
                        token_count as i64
                    ));
                }

                let sigs = analysis.signatures.to_string();
                let internal_blocks = analysis.internal_blocks;
                let roles = analysis.architectural_roles.iter().map(|s| s.to_string()).collect();
                Some((rel_path, source, deps, chunk_contents, sigs, internal_blocks, roles))
            }).collect();

            // RAM graph inversion
            let mut dependents_map: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
            for (rel_path, _, deps, _, _, _, _) in &parsed_results {
                for dep in deps {
                    dependents_map.entry(dep.clone()).or_default().push(rel_path.clone());
                }
            }

            // Execute raw insertions in an optimized transaction batch
            storage.conn.execute("BEGIN TRANSACTION", ()).await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

            let timestamp = crate::io::unicode::current_timestamp() as i64;

            for (rel_path, source, deps, chunks, signatures, internal_blocks, roles) in parsed_results {
                let name = std::path::Path::new(&rel_path).file_name()
                    .and_then(|f| f.to_str()).unwrap_or("file").to_string();
                let deps_json = serde_json::to_string(&deps).unwrap_or_default();
                let dependents = dependents_map.get(&rel_path).cloned().unwrap_or_default();
                let dependents_json = serde_json::to_string(&dependents).unwrap_or_default();
                let size = source.len() as i64;
                let line_count = source.lines().count() as i64;
                let chunk_count = chunks.len() as i64;

                let internal_blocks_json = serde_json::to_string(&internal_blocks).unwrap_or_default();
                let roles_json = serde_json::to_string(&roles).unwrap_or_default();
                let content_type = std::path::Path::new(&rel_path).extension().and_then(|e| e.to_str()).unwrap_or("text").to_string();
                let content_hash = crate::ast_explorer::cache::Cache::calculate_hash(&source).to_string();

                let mut buf_stmt = storage.conn.prepare(
                    "INSERT OR REPLACE INTO buffers (name, source_path, content, size, line_count, chunk_count, dependencies, dependents, internal_blocks, roles, content_type, content_hash, created_at, updated_at)
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
                ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

                buf_stmt.query(libsql::params![
                    name,
                    rel_path.clone(),
                    source,
                    size,
                    line_count,
                    chunk_count,
                    deps_json,
                    dependents_json,
                    internal_blocks_json,
                    roles_json,
                    content_type,
                    content_hash,
                    timestamp,
                    timestamp
                ]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

                let mut row_stmt = storage.conn.prepare("SELECT last_insert_rowid()").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                let mut row_rows = row_stmt.query(()).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                let last_id: i64 = if let Some(row) = row_rows.next().await.unwrap_or(None) {
                    row.get(0).unwrap_or(0)
                } else {
                    0
                };

                if last_id > 0 {
                    for (idx, (chunk_text, byte_start, byte_end, line_start, line_end, token_count)) in chunks.into_iter().enumerate() {
                        let chunk_hash = crate::ast_explorer::cache::Cache::calculate_hash(&chunk_text).to_string();
                        let mut chunk_stmt = storage.conn.prepare(
                            "INSERT INTO chunks (buffer_id, content, byte_start, byte_end, chunk_index, created_at, content_hash, is_definition, strategy, token_count, line_start, line_end, parent_file)
                             VALUES (?, ?, ?, ?, ?, ?, ?, 0, 'fixed_50_line', ?, ?, ?, ?)"
                        ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

                        chunk_stmt.query(libsql::params![
                            last_id,
                            chunk_text,
                            byte_start,
                            byte_end,
                            idx as i64,
                            timestamp,
                            chunk_hash,
                            token_count,
                            line_start,
                            line_end,
                            rel_path.clone()
                        ]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    }

                    if !signatures.trim().is_empty() {
                        let sig_hash = crate::ast_explorer::cache::Cache::calculate_hash(&signatures).to_string();
                        let mut chunk_stmt = storage.conn.prepare(
                            "INSERT INTO chunks (buffer_id, content, byte_start, byte_end, chunk_index, created_at, content_hash, is_definition, strategy, token_count, line_start, line_end, parent_file)
                             VALUES (?, ?, 0, 0, 9999, ?, ?, 1, 'ast_signature', 0, 0, 0, ?)"
                        ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

                        chunk_stmt.query(libsql::params![
                            last_id,
                            signatures,
                            timestamp,
                            sig_hash,
                            rel_path.clone()
                        ]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    }
                }
            }

            storage.conn.execute("COMMIT", ()).await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

            // Rebuild FTS5 index in bulk to prevent external content desyncs
            storage.conn.execute(
                "INSERT INTO chunks_fts(chunks_fts) VALUES('rebuild')",
                ()
            ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
    }

    // 4. Validate and Execute agent's raw SQL query against session database
    if is_like_scan(sql) {
        return Err(crate::error::StorageError::Database(
            "CONSTRAINT VIOLATION: Full table scans using LIKE on large text content columns are strictly forbidden. You MUST use FTS5 instead: `chunks_fts MATCH 'keyword'`. (Penalty: -10 Points)".to_string()
        ).into());
    }

    let mut sql_stmt = storage.conn.prepare(sql).await
        .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
    
    let mut sql_rows = sql_stmt.query(()).await
        .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

    // --- Dynamic Codebase Pull & Reindex for Transformational Queries ---
    let sql_upper = sql.trim().to_uppercase();
    let is_transformational = sql_upper.starts_with("INSERT") 
        || sql_upper.starts_with("UPDATE") 
        || sql_upper.starts_with("DELETE") 
        || sql_upper.starts_with("REPLACE") 
        || sql_upper.starts_with("DROP") 
        || sql_upper.starts_with("ALTER") 
        || sql_upper.starts_with("CREATE");

    if is_transformational {
        let repo_root = resolve_repo_root();
        
        // 1. Trigger Codebase Pull from AgentFS
        let agentfs_db_path = get_agentfs_db_path(&repo_root);
        if agentfs_db_path.exists() {
            if let Ok(agent_storage) = SqliteStorage::open(&agentfs_db_path).await {
                let _ = crate::core::agentfs::pull_from_agentfs(&agent_storage.conn, &repo_root, "/codebase").await;
            }
        }

        // 2. Reindex the CLI-Use-Tree Database (rlm.db)
        let tree_db_path = get_tree_db_path();
        if let Ok(mut tree_storage) = SqliteStorage::open(&tree_db_path).await {
            let dirs = vec![repo_root.clone()];
            let ignore = "";
            let extensions = "";
            
            // We spawn this so it doesn't block the immediate SQL return, but for simplicity we can await it
            // if we want to guarantee the index is fresh before returning. The prompt says "after every successful query".
            let embedder_box: Option<Box<dyn crate::embedding::Embedder>> = None;
            let _ = crate::core::indexer::index_directory(
                &mut tree_storage,
                embedder_box.as_deref(),
                &dirs,
                ignore,
                extensions,
                false, // embed
                false // force_rebuild
            ).await;
        }
    }
    // ----------------------------------------------------------------

    // Format the columns and rows as a dynamic JSON array
    let mut json_rows = Vec::new();
    
    // Dynamically discover columns returned by the query
    let col_count = sql_rows.column_count();
    let mut col_names = Vec::new();
    for idx in 0..col_count {
        if let Some(name) = sql_rows.column_name(idx) {
            col_names.push(name.to_string());
        } else {
            col_names.push(format!("col_{idx}"));
        }
    }

    while let Some(row) = sql_rows.next().await.map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
        let mut row_map = serde_json::Map::new();
        for (idx, name) in col_names.iter().enumerate() {
            let val = match row.get_value(idx as i32).map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
                libsql::Value::Null => serde_json::Value::Null,
                libsql::Value::Integer(i) => serde_json::Value::Number(serde_json::Number::from(i)),
                libsql::Value::Real(f) => serde_json::Value::Number(serde_json::Number::from_f64(f).unwrap_or_else(|| serde_json::Number::from(0))),
                libsql::Value::Text(s) => {
                    if s.trim().starts_with('[') || s.trim().starts_with('{') {
                        serde_json::from_str(&s).unwrap_or_else(|_| serde_json::Value::String(s))
                    } else {
                        serde_json::Value::String(s)
                    }
                }
                libsql::Value::Blob(_) => serde_json::Value::String("<blob>".to_string()),
            };
            row_map.insert(name.clone(), val);
        }
        json_rows.push(serde_json::Value::Object(row_map));
    }

    match format {
        OutputFormat::Text => {
            Ok(serde_json::to_string_pretty(&json_rows).unwrap_or_default() + "\n")
        }
        OutputFormat::Json | OutputFormat::Ndjson => {
            Ok(serde_json::to_string(&json_rows).unwrap_or_default())
        }
    }
}

async fn cmd_tree(
    command: &crate::cli::parser::TreeCommands,
    format: OutputFormat,
) -> Result<String> {
    use crate::cli::parser::TreeCommands;
    let db_path = get_tree_db_path();

    match command {
        TreeCommands::Update { paths, ignore, extensions } => {
            cmd_tree_ingest(&db_path, paths, ignore, extensions, false).await
        }
        TreeCommands::IndexAll { ignore, extensions } => {
            cmd_tree_ingest(&db_path, &vec![".".to_string()], ignore, extensions, true).await
        }
        TreeCommands::Query { sql } => {
            if is_like_scan(sql) {
                return Err(crate::error::StorageError::Database(
                    "CONSTRAINT VIOLATION: Full table scans using LIKE on large text content columns are strictly forbidden. You MUST use FTS5 instead: `chunks_fts MATCH 'keyword'`. (Penalty: -10 Points)".to_string()
                ).into());
            }

            let storage = SqliteStorage::open(&db_path).await?;
            storage.conn.execute_batch(crate::storage::schema::TREE_SCHEMA_SQL).await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

            let mut sql_stmt = storage.conn.prepare(sql).await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
            let mut sql_rows = sql_stmt.query(()).await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

            let mut json_rows = Vec::new();
            let col_count = sql_rows.column_count();
            let mut col_names = Vec::new();
            for idx in 0..col_count {
                if let Some(name) = sql_rows.column_name(idx) {
                    col_names.push(name.to_string());
                } else {
                    col_names.push(format!("col_{idx}"));
                }
            }

            while let Some(row) = sql_rows.next().await.map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
                let mut row_map = serde_json::Map::new();
                for (idx, name) in col_names.iter().enumerate() {
                    let val = match row.get_value(idx as i32).map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
                        libsql::Value::Null => serde_json::Value::Null,
                        libsql::Value::Integer(i) => serde_json::Value::Number(serde_json::Number::from(i)),
                        libsql::Value::Real(f) => serde_json::Value::Number(serde_json::Number::from_f64(f).unwrap_or_else(|| serde_json::Number::from(0))),
                        libsql::Value::Text(s) => serde_json::Value::String(s),
                        libsql::Value::Blob(_) => serde_json::Value::String("<blob>".to_string()),
                    };
                    row_map.insert(name.clone(), val);
                }
                json_rows.push(serde_json::Value::Object(row_map));
            }

            match format {
                OutputFormat::Text => {
                    Ok(serde_json::to_string_pretty(&json_rows).unwrap_or_default() + "\n")
                }
                OutputFormat::Json | OutputFormat::Ndjson => {
                    Ok(serde_json::to_string(&json_rows).unwrap_or_default())
                }
            }
        }
        TreeCommands::Merge { session, commit } => {
            let repo_root = resolve_repo_root();
            let main_db_path = repo_root.join(".opencode").join("cli-use-tree.db");
            let session_db_path = repo_root.join(".opencode").join(format!("cli-use-tree-{}.db", session));

            if !session_db_path.exists() {
                return Err(crate::error::StorageError::Database(format!("Session database for '{}' does not exist.", session)).into());
            }

            let storage = SqliteStorage::open(&main_db_path).await?;
            storage.conn.execute_batch(crate::storage::schema::TREE_SCHEMA_SQL).await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

            let session_path_str = session_db_path.to_string_lossy().to_string();
            let attach_query = format!("ATTACH DATABASE '{}' AS session_db", session_path_str.replace("'", "''"));
            storage.conn.execute(&attach_query, ()).await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

            storage.conn.execute("BEGIN TRANSACTION", ()).await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

            storage.conn.execute("INSERT OR REPLACE INTO main.file_tree SELECT * FROM session_db.file_tree", ()).await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

            storage.conn.execute("INSERT OR REPLACE INTO main.buffers SELECT * FROM session_db.buffers", ()).await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

            storage.conn.execute("INSERT OR REPLACE INTO main.chunks SELECT * FROM session_db.chunks", ()).await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

            let mut stmt = storage.conn.prepare("INSERT OR REPLACE INTO main.git_metadata (key, value) VALUES ('last_commit_hash', ?)").await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
            stmt.query(libsql::params![commit.clone()]).await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

            storage.conn.execute("COMMIT", ()).await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

            storage.conn.execute("DETACH DATABASE session_db", ()).await
                .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

            std::fs::remove_file(&session_db_path).ok();

            Ok(format!("Successfully merged session database for '{}' into main database at commit '{}'!\n", session, commit))
        }
    }
}

fn resolve_repo_root() -> std::path::PathBuf {
    let curr = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    if curr.join("opencode.json").exists() {
        return curr;
    }

    let mut search = curr.clone();
    let mut repo_root = curr.clone();
    let mut found = false;
    while let Some(parent) = search.parent() {
        if search.join("opencode.json").exists() || search.join(".git").exists() {
            repo_root = search.clone();
            found = true;
            break;
        }
        search = parent.to_path_buf();
    }
    if !found {
        curr
    } else {
        repo_root
    }
}

fn get_agentfs_db_path(repo_root: &std::path::Path) -> std::path::PathBuf {
    if let Ok(path) = std::env::var("AGENTFS_DB_PATH")
        .or_else(|_| std::env::var("OPENCODE_AGENTFS_DB"))
    {
        return std::path::PathBuf::from(path);
    }
    repo_root.join(".agentfs/agentfs.db")
}

fn get_tree_db_path() -> std::path::PathBuf {
    let repo_root = resolve_repo_root();
    let opencode_dir = repo_root.join(".opencode");
    if !opencode_dir.exists() {
        std::fs::create_dir_all(&opencode_dir).ok();
    }
    let main_db = opencode_dir.join("cli-use-tree.db");
    if let Ok(session_id) = std::env::var("OPENCODE_SESSION_ID") {
        if !session_id.trim().is_empty() {
            let session_db = opencode_dir.join(format!("cli-use-tree-{}.db", session_id));
            if !session_db.exists() && main_db.exists() {
                std::fs::copy(&main_db, &session_db).ok();
            }
            return session_db;
        }
    }
    main_db
}

async fn cmd_tree_ingest(
    db_path: &std::path::Path,
    paths: &[String],
    ignore_list: &str,
    extensions_list: &str,
    force_rebuild: bool,
) -> Result<String> {
    use rayon::prelude::*;
    use std::fs;

    if force_rebuild && db_path.exists() {
        fs::remove_file(db_path).ok();
    }

    let storage = SqliteStorage::open(db_path).await?;
    storage.conn.execute_batch(crate::storage::schema::TREE_SCHEMA_SQL).await
        .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

    let ignore_dirs: Vec<&str> = ignore_list.split(',').collect();
    let extensions: Vec<&str> = extensions_list.split(',').collect();

    let mut files = Vec::new();
    let repo_root = resolve_repo_root();

    for path_str in paths {
        let p = std::path::PathBuf::from(path_str);
        let absolute_path = if p.is_absolute() { p.clone() } else { repo_root.join(&p) };

        if absolute_path.is_file() {
            files.push(absolute_path);
        } else if absolute_path.is_dir() {
            let walker = ignore::WalkBuilder::new(&absolute_path)
                .hidden(true)
                .git_ignore(true)
                .build();

            for result in walker {
                if let Ok(entry) = result {
                    if entry.file_type().map_or(false, |ft| ft.is_file()) {
                        let file_path = entry.path();
                        let should_ignore = ignore_dirs.iter().any(|d| file_path.components().any(|c| c.as_os_str() == *d));
                        if should_ignore {
                            continue;
                        }
                        if let Some(ext) = file_path.extension() {
                            let ext_str = ext.to_string_lossy();
                            if extensions.contains(&ext_str.as_ref()) {
                                files.push(file_path.to_path_buf());
                            }
                        }
                    }
                }
            }
        }
    }

    // Capture metadata and parse ASTs in parallel using Rayon!
    let parsed_files: Vec<(String, String, i64, String, Vec<String>, Vec<(String, i64, i64, i64, i64, i64)>, String, Vec<String>, Vec<String>)> = files.par_iter().filter_map(|file_path| {
        let metadata = fs::metadata(file_path).ok()?;
        let size = metadata.len() as i64;
        let file_type = "file".to_string();
        let rel_path = file_path.strip_prefix(&repo_root).unwrap_or(file_path).to_string_lossy().to_string();
        
        // Read file contents and extract AST
        let source = fs::read_to_string(file_path).ok()?;
        let analysis = crate::ast_explorer::extractor::extract_signatures_and_imports(file_path, &source);
        
        let mut deps = Vec::new();
        for imp in &analysis.imports {
            if let Some(resolved) = crate::ast_explorer::resolver::resolve_import(&file_path.to_string_lossy(), imp, &repo_root) {
                if let Ok(canon) = fs::canonicalize(resolved) {
                    let rel_dep = canon.strip_prefix(&repo_root).unwrap_or(&canon).to_string_lossy().to_string();
                    deps.push(rel_dep);
                }
            }
        }

        // Chunking text into chunks of 50 lines with exact metadata
        let mut chunk_contents = Vec::new();
        let mut line_byte_offsets = Vec::new();
        let mut offset = 0;
        for line in source.lines() {
            line_byte_offsets.push(offset);
            offset += line.len() + 1;
        }
        
        let lines: Vec<&str> = source.lines().collect();
        for (idx, chunk) in lines.chunks(50).enumerate() {
            let chunk_text = chunk.join("\n");
            let chunk_lines_count = chunk.len();
            
            let line_start = idx * 50;
            let line_end = line_start + chunk_lines_count - 1;
            
            let byte_start = line_byte_offsets.get(line_start).cloned().unwrap_or(0);
            let last_line_idx = line_end;
            let last_line_start = line_byte_offsets.get(last_line_idx).cloned().unwrap_or(byte_start);
            let last_line_len = chunk.last().map(|l| l.len()).unwrap_or(0);
            let byte_end = last_line_start + last_line_len;
            
            let token_count = (chunk_text.len() / 4).max(1);
            
            chunk_contents.push((
                chunk_text,
                byte_start as i64,
                byte_end as i64,
                (line_start + 1) as i64,
                (line_end + 1) as i64,
                token_count as i64
            ));
        }

        let sigs = analysis.signatures.to_string();
        let internal_blocks = analysis.internal_blocks;
        let roles = analysis.architectural_roles.iter().map(|s| s.to_string()).collect();
        Some((rel_path, file_type, size, source, deps, chunk_contents, sigs, internal_blocks, roles))
    }).collect();

    let count = parsed_files.len();

    // RAM graph inversion
    let mut dependents_map: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    for (rel_path, _, _, _, deps, _, _, _, _) in &parsed_files {
        for dep in deps {
            dependents_map.entry(dep.clone()).or_default().push(rel_path.clone());
        }
    }

    // Batch insert into file_tree, buffers, and chunks
    storage.conn.execute("BEGIN TRANSACTION", ()).await
        .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

    let timestamp = crate::io::unicode::current_timestamp() as i64;

    for (rel_path, f_type, size, source, deps, chunks, signatures, internal_blocks, roles) in parsed_files {
        let ext = std::path::Path::new(&rel_path).extension().and_then(|e| e.to_str()).map(|s| s.to_string());
        
        let mut stmt = storage.conn.prepare(
            "INSERT OR REPLACE INTO file_tree (path, type, extension, size, updated_at)
             VALUES (?, ?, ?, ?, ?)"
        ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

        stmt.query(libsql::params![rel_path.clone(), f_type.clone(), ext.clone(), size, timestamp]).await
            .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

        // 2. Insert into buffers
        let name = std::path::Path::new(&rel_path).file_name()
            .and_then(|f| f.to_str()).unwrap_or("file").to_string();
        let deps_json = serde_json::to_string(&deps).unwrap_or_default();
        let dependents = dependents_map.get(&rel_path).cloned().unwrap_or_default();
        let dependents_json = serde_json::to_string(&dependents).unwrap_or_default();
        let line_count = source.lines().count() as i64;
        let chunk_count = chunks.len() as i64;

        let internal_blocks_json = serde_json::to_string(&internal_blocks).unwrap_or_default();
        let roles_json = serde_json::to_string(&roles).unwrap_or_default();
        let content_type = ext.unwrap_or_else(|| "text".to_string());
        let content_hash = crate::ast_explorer::cache::Cache::calculate_hash(&source).to_string();

        let mut buf_stmt = storage.conn.prepare(
            "INSERT OR REPLACE INTO buffers (name, source_path, content, size, line_count, chunk_count, dependencies, dependents, internal_blocks, roles, content_type, content_hash, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
        ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

        buf_stmt.query(libsql::params![
            name,
            rel_path.clone(),
            source,
            size,
            line_count,
            chunk_count,
            deps_json,
            dependents_json,
            internal_blocks_json,
            roles_json,
            content_type,
            content_hash,
            timestamp,
            timestamp
        ]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

        let mut row_stmt = storage.conn.prepare("SELECT last_insert_rowid()").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
        let mut row_rows = row_stmt.query(()).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
        let last_id: i64 = if let Some(row) = row_rows.next().await.unwrap_or(None) {
            row.get(0).unwrap_or(0)
        } else {
            0
        };

        if last_id > 0 {
            for (idx, (chunk_text, byte_start, byte_end, line_start, line_end, token_count)) in chunks.into_iter().enumerate() {
                let chunk_hash = crate::ast_explorer::cache::Cache::calculate_hash(&chunk_text).to_string();
                let mut chunk_stmt = storage.conn.prepare(
                    "INSERT INTO chunks (buffer_id, content, byte_start, byte_end, chunk_index, created_at, content_hash, is_definition, strategy, token_count, line_start, line_end, parent_file)
                     VALUES (?, ?, ?, ?, ?, ?, ?, 0, 'fixed_50_line', ?, ?, ?, ?)"
                ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

                chunk_stmt.query(libsql::params![
                    last_id,
                    chunk_text,
                    byte_start,
                    byte_end,
                    idx as i64,
                    timestamp,
                    chunk_hash,
                    token_count,
                    line_start,
                    line_end,
                    rel_path.clone()
                ]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
            }

            if !signatures.trim().is_empty() {
                let sig_hash = crate::ast_explorer::cache::Cache::calculate_hash(&signatures).to_string();
                let mut chunk_stmt = storage.conn.prepare(
                    "INSERT INTO chunks (buffer_id, content, byte_start, byte_end, chunk_index, created_at, content_hash, is_definition, strategy, token_count, line_start, line_end, parent_file)
                     VALUES (?, ?, 0, 0, 9999, ?, ?, 1, 'ast_signature', 0, 0, 0, ?)"
                ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

                chunk_stmt.query(libsql::params![
                    last_id,
                    signatures,
                    timestamp,
                    sig_hash,
                    rel_path.clone()
                ]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
            }
        }
    }

    storage.conn.execute("COMMIT", ()).await
        .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

    // Rebuild FTS5 indexes in bulk to prevent desync errors
    storage.conn.execute(
        "INSERT INTO file_tree_fts(file_tree_fts) VALUES('rebuild')",
        ()
    ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

    storage.conn.execute(
        "INSERT INTO chunks_fts(chunks_fts) VALUES('rebuild')",
        ()
    ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

    Ok(format!("Successfully indexed {} files in the architecture tree database!\n", count))
}

/// Formats a score for display, using scientific notation for very small values.
fn format_score(score: f64) -> String {
    if score == 0.0 {
        "0".to_string()
    } else if score.abs() < 0.0001 {
        format!("{score:.2e}")
    } else {
        format!("{score:.4}")
    }
}

pub fn format_search_results(
    results: &[SearchResult],
    query: &str,
    mode: &str,
    format: OutputFormat,
    top_k_files: usize,
    max_chunks_per_file: usize,
    paths_only: bool,
) -> String {
    if paths_only {
        let mut seen = std::collections::HashSet::new();
        let mut unique_paths = Vec::new();
        for r in results {
            if let Some(ref path) = r.file_path {
                if seen.insert(path.clone()) {
                    unique_paths.push(path.clone());
                }
            }
        }
        unique_paths.truncate(top_k_files);

        return match format {
            OutputFormat::Json | OutputFormat::Ndjson => {
                serde_json::to_string_pretty(&unique_paths).unwrap_or_else(|_| "[]".to_string())
            }
            OutputFormat::Text => {
                if unique_paths.is_empty() {
                    format!("No paths found matching the query: \"{query}\"\n")
                } else {
                    unique_paths.join("\n") + "\n"
                }
            }
        };
    }

    match format {
        OutputFormat::Text => {
            if results.is_empty() {
                return format!("No results found for query: \"{query}\"\n");
            }

            // Group by file path
            let mut grouped: std::collections::HashMap<String, Vec<&SearchResult>> = std::collections::HashMap::new();
            
            for r in results {
                let path = r.file_path.clone().unwrap_or_else(|| "unknown".to_string());
                grouped.entry(path).or_default().push(r);
            }

            let mut grouped_vec: Vec<(String, f64, Vec<&SearchResult>)> = grouped.into_iter().map(|(path, mut chunks)| {
                chunks.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
                let max_score = chunks.first().map(|c| c.score).unwrap_or(0.0);
                chunks.truncate(max_chunks_per_file);
                (path, max_score, chunks)
            }).collect();

            grouped_vec.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            grouped_vec.truncate(top_k_files);

            let mut output = String::new();
            let _ = writeln!(
                output,
                "Search results for \"{query}\" ({mode} mode, {} files):\n",
                grouped_vec.len()
            );

            for (path, max_score, chunks) in grouped_vec {
                let _ = writeln!(output, "📄 File: {} (Max Score: {:.4})", path, max_score);
                let _ = writeln!(
                    output,
                    "  {:<10} {:<12} {:<6} {:<12} {:<12}",
                    "Chunk ID", "Score", "Type", "Semantic", "BM25"
                );
                output.push_str(&format!("  {}\n", "-".repeat(60)));

                for result in chunks {
                    let semantic = result
                        .semantic_score
                        .map_or_else(|| "-".to_string(), |s| format_score(f64::from(s)));
                    let bm25 = result
                        .bm25_score
                        .map_or_else(|| "-".to_string(), format_score);
                    
                    let chunk_type = if result.is_definition { "[DEF]" } else { "[REF]" };

                    let _ = writeln!(
                        output,
                        "  {:<10} {:<12.4} {:<6} {:<12} {:<12}",
                        result.chunk_id, result.score, chunk_type, semantic, bm25
                    );

                    // Show content preview if available
                    if let Some(ref preview) = result.content_preview {
                        let _ = writeln!(output, "    Preview: {preview}");
                    }
                }
                output.push('\n');
            }

            output.push_str("Use 'opencode-search chunk get <id>' to retrieve chunk content.\n");
            output
        }
        OutputFormat::Json | OutputFormat::Ndjson => {
            // Group by file path
            let mut grouped: std::collections::HashMap<String, Vec<&SearchResult>> = std::collections::HashMap::new();
            
            for r in results {
                let path = r.file_path.clone().unwrap_or_else(|| "unknown".to_string());
                grouped.entry(path).or_default().push(r);
            }

            // Convert to vector and sort by highest chunk score within the file
            let mut grouped_vec: Vec<(String, f64, Vec<&SearchResult>)> = grouped.into_iter().map(|(path, mut chunks)| {
                chunks.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
                let max_score = chunks.first().map(|c| c.score).unwrap_or(0.0);
                // Truncate to max_chunks_per_file
                chunks.truncate(max_chunks_per_file);
                (path, max_score, chunks)
            }).collect();

            // Sort files by max score
            grouped_vec.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            
            // Truncate files to top_k_files
            grouped_vec.truncate(top_k_files);

            let json = serde_json::json!({
                "query": query,
                "mode": mode,
                "returned_files_count": grouped_vec.len(),
                "results": grouped_vec.into_iter().map(|(path, max_score, chunks)| {
                    serde_json::json!({
                        "file_path": path,
                        "max_score": max_score,
                        "chunks": chunks.into_iter().map(|r| {
                            let mut obj = serde_json::json!({
                                "chunk_id": r.chunk_id,
                                "score": r.score,
                                "is_definition": r.is_definition,
                                "semantic_score": r.semantic_score,
                                "bm25_score": r.bm25_score
                            });
                            if let Some(ref preview) = r.content_preview {
                                obj["content_preview"] = serde_json::json!(preview);
                            }
                            obj
                        }).collect::<Vec<_>>()
                    })
                }).collect::<Vec<_>>()
            });
            serde_json::to_string_pretty(&json).unwrap_or_default()
        }
    }
}

// ==================== Chunk Commands ====================

async fn cmd_chunk_get(
    db_path: &std::path::Path,
    chunk_id: i64,
    include_metadata: bool,
    format: OutputFormat,
) -> Result<String> {
    let storage = SqliteStorage::open(db_path).await?;

    let chunk = storage
        .get_chunk(chunk_id).await?
        .ok_or(StorageError::ChunkNotFound { id: chunk_id })?;

    match format {
        OutputFormat::Text => {
            if include_metadata {
                let mut output = String::new();
                let _ = writeln!(output, "Chunk ID: {}", chunk.id.unwrap_or(0));
                let _ = writeln!(output, "Buffer ID: {}", chunk.buffer_id);
                let _ = writeln!(output, "Index: {}", chunk.index);
                let _ = writeln!(
                    output,
                    "Byte range: {}..{}",
                    chunk.byte_range.start, chunk.byte_range.end
                );
                let _ = writeln!(output, "Size: {} bytes", chunk.size());
                output.push_str("---\n");
                output.push_str(&chunk.content);
                if !chunk.content.ends_with('\n') {
                    output.push('\n');
                }
                Ok(output)
            } else {
                // Plain content output for pass-by-reference use case
                Ok(chunk.content)
            }
        }
        OutputFormat::Json | OutputFormat::Ndjson => {
            let json = serde_json::json!({
                "chunk_id": chunk.id,
                "buffer_id": chunk.buffer_id,
                "index": chunk.index,
                "byte_range": {
                    "start": chunk.byte_range.start,
                    "end": chunk.byte_range.end
                },
                "size": chunk.size(),
                "content": chunk.content
            });
            Ok(serde_json::to_string_pretty(&json).unwrap_or_default())
        }
    }
}

async fn cmd_chunk_list(
    db_path: &std::path::Path,
    identifier: &str,
    show_preview: bool,
    preview_len: usize,
    format: OutputFormat,
) -> Result<String> {
    let storage = SqliteStorage::open(db_path).await?;
    let buffer = resolve_buffer(&storage, identifier).await?;
    let buffer_id = buffer.id.unwrap_or(0);

    let chunks = storage.get_chunks(buffer_id).await?;

    match format {
        OutputFormat::Text => {
            if chunks.is_empty() {
                return Ok(format!(
                    "No chunks found for buffer: {}\n",
                    buffer.name.as_deref().unwrap_or(&buffer_id.to_string())
                ));
            }

            let mut output = String::new();
            let _ = writeln!(
                output,
                "Chunks for buffer '{}' ({} chunks):\n",
                buffer.name.as_deref().unwrap_or(&buffer_id.to_string()),
                chunks.len()
            );

            if show_preview {
                let _ = writeln!(
                    output,
                    "{:<8} {:<6} {:<12} {:<12} Preview",
                    "ID", "Index", "Start", "Size"
                );
                output.push_str(&"-".repeat(70));
                output.push('\n');

                for chunk in &chunks {
                    let preview: String = chunk
                        .content
                        .chars()
                        .take(preview_len)
                        .map(|c| if c == '\n' { ' ' } else { c })
                        .collect();
                    let preview = if chunk.content.len() > preview_len {
                        format!("{preview}...")
                    } else {
                        preview
                    };

                    let _ = writeln!(
                        output,
                        "{:<8} {:<6} {:<12} {:<12} {}",
                        chunk.id.unwrap_or(0),
                        chunk.index,
                        chunk.byte_range.start,
                        chunk.size(),
                        preview
                    );
                }
            } else {
                let _ = writeln!(
                    output,
                    "{:<8} {:<6} {:<12} {:<12}",
                    "ID", "Index", "Start", "Size"
                );
                output.push_str(&"-".repeat(40));
                output.push('\n');

                for chunk in &chunks {
                    let _ = writeln!(
                        output,
                        "{:<8} {:<6} {:<12} {:<12}",
                        chunk.id.unwrap_or(0),
                        chunk.index,
                        chunk.byte_range.start,
                        chunk.size()
                    );
                }
            }

            Ok(output)
        }
        OutputFormat::Json | OutputFormat::Ndjson => {
            let json = serde_json::json!({
                "buffer_id": buffer_id,
                "buffer_name": buffer.name,
                "chunk_count": chunks.len(),
                "chunks": chunks.iter().map(|c| {
                    let mut obj = serde_json::json!({
                        "id": c.id,
                        "index": c.index,
                        "byte_range": {
                            "start": c.byte_range.start,
                            "end": c.byte_range.end
                        },
                        "size": c.size()
                    });
                    if show_preview {
                        let preview: String = c.content.chars().take(preview_len).collect();
                        obj["preview"] = serde_json::Value::String(preview);
                    }
                    obj
                }).collect::<Vec<_>>()
            });
            Ok(serde_json::to_string_pretty(&json).unwrap_or_default())
        }
    }
}

async fn cmd_chunk_embed(
    db_path: &std::path::Path,
    identifier: &str,
    _force: bool,
    format: OutputFormat,
) -> Result<String> {
    let mut storage = open_storage(db_path).await?;
    let buffer = resolve_buffer(&storage, identifier).await?;
    let buffer_id = buffer.id.unwrap_or(0);
    let buffer_name = buffer.name.unwrap_or_else(|| buffer_id.to_string());

    let embedder = create_embedder(false)?;
    let count = crate::search::embed_buffer_chunks(&mut storage, embedder.as_ref(), buffer_id).await?;

    match format {
        OutputFormat::Text => {
            let mut output = String::new();
            output.push_str(&format!(
                "Embedded {} chunks using model '{}' inside buffer '{}'\n",
                count, embedder.model_name(), buffer_name
            ));
            Ok(output)
        }
        OutputFormat::Json | OutputFormat::Ndjson => {
            let json = serde_json::json!({
                "buffer_id": buffer_id,
                "buffer_name": buffer_name,
                "embedded_count": count,
                "model_name": embedder.model_name()
            });
            Ok(serde_json::to_string_pretty(&json).unwrap_or_default())
        }
    }
}

async fn cmd_chunk_status(db_path: &std::path::Path, format: OutputFormat) -> Result<String> {
    let storage = SqliteStorage::open(db_path).await?;
    let buffers = storage.list_buffers().await?;

    let mut buffer_stats: Vec<(String, i64, usize, usize)> = Vec::new();

    for buffer in &buffers {
        let buffer_id = buffer.id.unwrap_or(0);
        let buffer_name = buffer.name.clone().unwrap_or_else(|| buffer_id.to_string());
        let chunks = storage.get_chunks(buffer_id).await?;
        let chunk_count = chunks.len();

        let mut embedded_count = 0;
        for chunk in &chunks {
            if let Some(cid) = chunk.id
                && storage.has_embedding(cid).await?
            {
                embedded_count += 1;
            }
        }

        buffer_stats.push((buffer_name, buffer_id, chunk_count, embedded_count));
    }

    let total_chunks: usize = buffer_stats.iter().map(|(_, _, c, _)| c).sum();
    let total_embedded: usize = buffer_stats.iter().map(|(_, _, _, e)| e).sum();

    match format {
        OutputFormat::Text => {
            let mut output = String::new();
            output.push_str("Embedding Status\n");
            output.push_str("================\n\n");
            let _ = writeln!(
                output,
                "Total: {total_embedded}/{total_chunks} chunks embedded\n"
            );

            if !buffer_stats.is_empty() {
                let _ = writeln!(
                    output,
                    "{:<6} {:<20} {:<10} {:<10} Status",
                    "ID", "Name", "Chunks", "Embedded"
                );
                output.push_str(&"-".repeat(60));
                output.push('\n');

                for (name, id, chunks, embedded) in &buffer_stats {
                    let status = if *embedded == *chunks {
                        "✓ complete"
                    } else if *embedded > 0 {
                        "◐ partial"
                    } else {
                        "○ none"
                    };

                    let _ = writeln!(
                        output,
                        "{:<6} {:<20} {:<10} {:<10} {}",
                        id,
                        truncate_str(name, 20),
                        chunks,
                        embedded,
                        status
                    );
                }
            }

            Ok(output)
        }
        OutputFormat::Json | OutputFormat::Ndjson => {
            let json = serde_json::json!({
                "total_chunks": total_chunks,
                "total_embedded": total_embedded,
                "buffers": buffer_stats.iter().map(|(name, id, chunks, embedded)| {
                    serde_json::json!({
                        "buffer_id": id,
                        "name": name,
                        "chunk_count": chunks,
                        "embedded_count": embedded,
                        "fully_embedded": chunks == embedded
                    })
                }).collect::<Vec<_>>()
            });
            Ok(serde_json::to_string_pretty(&json).unwrap_or_default())
        }
    }
}

/// Truncates a string to max length with ellipsis.
fn truncate_str(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else if max_len <= 3 {
        s[..max_len].to_string()
    } else {
        format!("{}...", &s[..max_len - 3])
    }
}

fn is_like_scan(sql: &str) -> bool {
    let s = sql.to_uppercase();
    (s.contains("LIKE") && s.contains("CONTENT")) || (s.contains("LIKE") && s.contains("CHUNKS")) || (s.contains("LIKE") && s.contains("BUFFERS"))
}

fn get_obsidian_db_path() -> std::path::PathBuf {
    let repo_root = resolve_repo_root();
    let opencode_dir = repo_root.join(".opencode");
    if !opencode_dir.exists() {
        std::fs::create_dir_all(&opencode_dir).ok();
    }
    opencode_dir.join("obsidian.db")
}

async fn cmd_obsidian(
    command: &crate::cli::parser::ObsidianCommands,
    format: OutputFormat,
) -> Result<String> {
    use crate::cli::parser::ObsidianCommands;
    let db_path = get_obsidian_db_path();

    match command {
        ObsidianCommands::Index { vault_path } => {
            cmd_obsidian_index(&db_path, vault_path, false).await
        }
        ObsidianCommands::Update { vault_path } => {
            cmd_obsidian_index(&db_path, vault_path, true).await
        }
        ObsidianCommands::Query { sql } => {
            cmd_obsidian_query(&db_path, sql, format).await
        }
    }
}

async fn cmd_obsidian_index(
    db_path: &std::path::Path,
    vault_path: &str,
    is_incremental: bool,
) -> Result<String> {
    use std::path::Path;
    use std::fs;
    use std::time::UNIX_EPOCH;

    let storage = SqliteStorage::open(db_path).await?;
    storage.conn.execute_batch(crate::storage::schema::OBSIDIAN_SCHEMA_SQL).await
        .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

    // State caching variables
    let mut db_nodes: std::collections::HashMap<String, (i64, i64, i64, String)> = std::collections::HashMap::new();
    let mut name_to_id: std::collections::HashMap<String, i64> = std::collections::HashMap::new();

    if !is_incremental {
        // Clear old Obsidian records for a full rebuild
        storage.conn.execute("DELETE FROM obs_nodes", ()).await
            .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
        storage.conn.execute("DELETE FROM obs_edges", ()).await
            .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
    } else {
        // Load existing nodes for incremental auto-diffing
        let mut exist_stmt = storage.conn.prepare("SELECT id, path, name, size, mtime, content_hash FROM obs_nodes").await
            .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
        let mut exist_rows = exist_stmt.query(()).await
            .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
        while let Some(row) = exist_rows.next().await.map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
            let id: i64 = row.get(0).unwrap_or(0);
            let path: String = row.get(1).unwrap_or_default();
            let name: String = row.get(2).unwrap_or_default();
            let size: i64 = row.get(3).unwrap_or(0);
            let mtime: i64 = row.get(4).unwrap_or(0);
            let hash: String = row.get(5).unwrap_or_default();
            
            db_nodes.insert(path.clone(), (id, size, mtime, hash));
            name_to_id.insert(name, id);
        }
    }

    // Pass 1: Walk the filesystem, check lstat (size/mtime), diff hashes
    let mut to_parse = Vec::new();
    let mut fs_paths = std::collections::HashSet::new();

    let walker = ignore::WalkBuilder::new(vault_path)
        .hidden(true)
        .git_ignore(true)
        .build();

    let repo_root = Path::new(vault_path);

    for result in walker {
        if let Ok(entry) = result {
            if entry.file_type().map_or(false, |ft| ft.is_file()) {
                let file_path = entry.path();
                if file_path.extension().and_then(|s| s.to_str()) != Some("md") {
                    continue;
                }

                let rel_path = file_path.strip_prefix(repo_root)
                    .unwrap_or(file_path)
                    .to_string_lossy()
                    .to_string();

                fs_paths.insert(rel_path.clone());

                if is_incremental {
                    if let Ok(metadata) = fs::metadata(file_path) {
                        let fs_size = metadata.len() as i64;
                        let fs_mtime = metadata.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or(0);

                        if let Some((_, db_size, db_mtime, db_hash)) = db_nodes.get(&rel_path) {
                            if *db_size == fs_size && *db_mtime == fs_mtime {
                                // Fast path: No change
                                continue;
                            }
                            
                            // Mismatch: Read and hash content
                            if let Ok(content) = fs::read_to_string(file_path) {
                                let fs_hash = crate::ast_explorer::cache::Cache::calculate_hash(&content).to_string();
                                if fs_hash == *db_hash {
                                    // Hash matched despite mtime/size change (e.g. touch)
                                    // Just update metadata in DB, no need to re-parse AST/edges
                                    let mut stmt = storage.conn.prepare("UPDATE obs_nodes SET size = ?, mtime = ? WHERE path = ?").await
                                        .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                                    stmt.query(libsql::params![fs_size, fs_mtime, rel_path]).await.ok();
                                    continue;
                                }
                            }
                        }
                    }
                }
                
                // Add to process list (New or genuinely modified)
                to_parse.push(file_path.to_path_buf());
            }
        }
    }

    // Identify deleted files
    let mut deleted_count = 0;
    if is_incremental {
        for (db_path_key, (db_id, _, _, _)) in &db_nodes {
            if !fs_paths.contains(db_path_key) {
                // File deleted from disk, remove from DB
                let mut del_stmt = storage.conn.prepare("DELETE FROM obs_nodes WHERE path = ?").await
                    .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                del_stmt.query(libsql::params![db_path_key.clone()]).await
                    .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                
                // Edges matching this node will be removed by ON DELETE CASCADE if configured, 
                // but since it's sqlite we should manually delete edges
                let mut del_edge_stmt = storage.conn.prepare("DELETE FROM obs_edges WHERE source_id = ?").await
                    .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                del_edge_stmt.query(libsql::params![*db_id]).await
                    .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    
                deleted_count += 1;
            }
        }
    }

    if is_incremental && to_parse.is_empty() && deleted_count == 0 {
        return Ok("Obsidian index up to date. No changes detected.\n".to_string());
    }

    let timestamp = crate::io::unicode::current_timestamp() as i64;
    let mut node_upsert_count = 0;
    let mut edge_upsert_count = 0;

    // Pass 2: Parse and upsert ONLY the required files
    for file_path in &to_parse {
        if let Ok(content) = fs::read_to_string(file_path) {
            let metadata = fs::metadata(file_path).ok();
            let size = metadata.as_ref().map(|m| m.len() as i64).unwrap_or(0);
            let mtime = metadata.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or(0);
            let content_hash = crate::ast_explorer::cache::Cache::calculate_hash(&content).to_string();

            let name = file_path.file_stem().and_then(|s| s.to_str()).unwrap_or("unnamed").to_string();
            let rel_path = file_path.strip_prefix(repo_root)
                .unwrap_or(file_path)
                .to_string_lossy()
                .to_string();

            // Simple frontmatter extraction and YAML-to-JSON conversion
            let mut frontmatter_json = "{}".to_string();
            let mut frontmatter_raw = String::new();
            if content.starts_with("---\n") || content.starts_with("---\r\n") {
                if let Some(end_idx) = content[4..].find("\n---") {
                    frontmatter_raw = content[4..4 + end_idx].to_string();
                    if let Ok(yaml_value) = serde_yaml::from_str::<serde_json::Value>(&frontmatter_raw) {
                        frontmatter_json = serde_json::to_string(&yaml_value).unwrap_or_else(|_| "{}".to_string());
                    }
                }
            }

            let tags_json = "[]"; // Simplified tags for now

            // Upsert Node
            let mut stmt = storage.conn.prepare(
                "INSERT OR REPLACE INTO obs_nodes (vault, path, name, content, frontmatter, tags, size, mtime, content_hash, created_at, updated_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
            ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

            stmt.query(libsql::params![
                vault_path,
                rel_path.clone(),
                name.clone(),
                content.clone(),
                frontmatter_json.clone(),
                tags_json,
                size,
                mtime,
                content_hash,
                timestamp,
                timestamp
            ]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

            let mut row_stmt = storage.conn.prepare("SELECT id FROM obs_nodes WHERE path = ?").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
            let mut row_rows = row_stmt.query(libsql::params![rel_path]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
            let node_id: i64 = if let Some(row) = row_rows.next().await.unwrap_or(None) {
                row.get(0).unwrap_or(0)
            } else {
                0
            };

            if node_id > 0 {
                name_to_id.insert(name.clone(), node_id);
                node_upsert_count += 1;

                // --- PROCEDURAL PROMPT FACTORY ROUTING ---
                let frontmatter_str = frontmatter_json.clone();
                let category_re = regex::Regex::new("(?i)\"category\":\\s*\"([^\"]+)\"").unwrap_or_else(|_| regex::Regex::new("").unwrap());
                
                let mut entity_type = String::new();
                if let Some(caps) = category_re.captures(&frontmatter_str) {
                    if let Some(m) = caps.get(1) {
                        entity_type = m.as_str().trim().to_string();
                    }
                }

                // Delete old records before inserting to simulate REPLACE
                let mut del_sub = storage.conn.prepare("DELETE FROM pf_sub_issue_root WHERE node_id = ?").await.unwrap();
                del_sub.query(libsql::params![node_id]).await.ok();
                let mut del_impl = storage.conn.prepare("DELETE FROM pf_implementation_plan WHERE node_id = ?").await.unwrap();
                del_impl.query(libsql::params![node_id]).await.ok();
                let mut del_exec = storage.conn.prepare("DELETE FROM pf_execution_prompt WHERE node_id = ?").await.unwrap();
                del_exec.query(libsql::params![node_id]).await.ok();
                let mut del_test = storage.conn.prepare("DELETE FROM pf_test_definition WHERE node_id = ?").await.unwrap();
                del_test.query(libsql::params![node_id]).await.ok();

                let body = if let Some(end_idx) = content.find("\n---") {
                    content[end_idx + 4..].to_string()
                } else {
                    content.clone()
                };

                if entity_type == "Sub-Issue" {
                    let purpose_re = regex::Regex::new(r"(?i)\*\*Purpose:\*\*\s*(.*?)\n").unwrap();
                    let purpose = purpose_re.captures(&body).and_then(|c| c.get(1)).map(|m| m.as_str().trim().to_string()).unwrap_or_default();
                    
                    let mut stmt = storage.conn.prepare(
                        "INSERT INTO pf_sub_issue_root (node_id, purpose) VALUES (?, ?)"
                    ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    stmt.query(libsql::params![node_id, purpose]).await.ok();
                } 
                else if entity_type == "Implementation Plan" {
                    let target_files_re = regex::Regex::new(r"(?i)\*\s*\*\*Target Files:\*\*\s*(.*?)\n").unwrap();
                    let strategy_re = regex::Regex::new(r"(?i)\*\s*\*\*Strategy:\*\*\s*(.*)> 🛑 \*\*STOP").unwrap();
                    
                    let target_files = target_files_re.captures(&body).and_then(|c| c.get(1)).map(|m| m.as_str().trim().to_string()).unwrap_or_default();
                    let strategy = strategy_re.captures(&body).and_then(|c| c.get(1)).map(|m| m.as_str().trim().to_string()).unwrap_or_else(|| body.clone());
                    
                    let mut stmt = storage.conn.prepare(
                        "INSERT INTO pf_implementation_plan (node_id, target_files, strategy) VALUES (?, ?, ?)"
                    ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    stmt.query(libsql::params![node_id, target_files, strategy]).await.ok();
                }
                else if entity_type == "Prompt" {
                    let goal_re = regex::Regex::new(r"<goal>\s*(.*?)\s*</goal>").unwrap();
                    let tf_re = regex::Regex::new(r"<target_folder_structure>\s*(.*?)\s*</target_folder_structure>").unwrap();
                    let ac_re = regex::Regex::new(r"<architecture_constraints>\s*(.*?)\s*</architecture_constraints>").unwrap();
                    let ec_re = regex::Regex::new(r"<exact_code_blocks>\s*(.*?)\s*</exact_code_blocks>").unwrap();
                    let actions_re = regex::Regex::new(r"<actions>\s*(.*?)\s*</actions>").unwrap();

                    let goal = goal_re.captures(&body).and_then(|c| c.get(1)).map(|m| m.as_str().trim().to_string()).unwrap_or_default();
                    let tf = tf_re.captures(&body).and_then(|c| c.get(1)).map(|m| m.as_str().trim().to_string()).unwrap_or_default();
                    let ac = ac_re.captures(&body).and_then(|c| c.get(1)).map(|m| m.as_str().trim().to_string()).unwrap_or_default();
                    let ec = ec_re.captures(&body).and_then(|c| c.get(1)).map(|m| m.as_str().trim().to_string()).unwrap_or_default();
                    let actions = actions_re.captures(&body).and_then(|c| c.get(1)).map(|m| m.as_str().trim().to_string()).unwrap_or_default();

                    let mut stmt = storage.conn.prepare(
                        "INSERT INTO pf_execution_prompt (node_id, execution_type, goal, target_folder_structure, architecture_constraints, exact_code_blocks, actions) VALUES (?, 'Execute', ?, ?, ?, ?, ?)"
                    ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    stmt.query(libsql::params![node_id, goal, tf, ac, ec, actions]).await.ok();
                }
                else if entity_type == "TestDefinition" {
                    let mut stmt = storage.conn.prepare(
                        "INSERT INTO pf_test_definition (node_id, test_code) VALUES (?, ?)"
                    ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    stmt.query(libsql::params![node_id, body]).await.ok();
                }
                // -----------------------------------------

                // Delete old edges
                let mut del_edge_stmt = storage.conn.prepare("DELETE FROM obs_edges WHERE source_id = ?").await
                    .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                del_edge_stmt.query(libsql::params![node_id]).await.ok();

                // Parse and insert new edges
                let links = obsidian_parser::note::parser::parse_links(&content);
                for target_name in links {
                    // Try to resolve the target to an ID if it exists in name_to_id cache
                    // If not, we store 0 as an unresolved link or try to query the DB
                    let target_id = name_to_id.get(target_name).cloned().unwrap_or(0);
                    // (For perfection, a secondary edge resolution pass would fix target_ids later if newly created)

                    let mut edge_stmt = storage.conn.prepare(
                        "INSERT INTO obs_edges (source_id, target_id, relation_type, context)
                         VALUES (?, ?, 'wikilink', ?)"
                    ).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

                    edge_stmt.query(libsql::params![
                        node_id,
                        target_id,
                        format!("Link to {target_name}")
                    ]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    
                    edge_upsert_count += 1;
                }
            }
        }
    }

    // Pass 3: Edge Repair
    // To ensure graph integrity, we do a quick sweep to update target_ids for any links that were created with target_id = 0
    let mut repair_stmt = storage.conn.prepare("UPDATE obs_edges SET target_id = (SELECT id FROM obs_nodes WHERE obs_nodes.name = SUBSTR(context, 9)) WHERE target_id = 0").await
        .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
    repair_stmt.query(()).await.ok();

    // 4. Rebuild FTS5 Virtual Table if any changes were made
    if node_upsert_count > 0 || deleted_count > 0 {
        storage.conn.execute("INSERT INTO obs_nodes_fts(obs_nodes_fts) VALUES('rebuild')", ()).await
            .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
    }

    Ok(format!(
        "Obsidian index updated: {} parsed, {} deleted, {} wikilinks extracted.\n",
        node_upsert_count, deleted_count, edge_upsert_count
    ))
}

async fn cmd_obsidian_query(
    db_path: &std::path::Path,
    sql: &str,
    format: OutputFormat,
) -> Result<String> {
    let storage = SqliteStorage::open(db_path).await?;
    storage.conn.execute_batch(crate::storage::schema::OBSIDIAN_SCHEMA_SQL).await
        .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

    let mut sql_stmt = storage.conn.prepare(sql).await
        .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
    let mut sql_rows = sql_stmt.query(()).await
        .map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

    // --- Dynamic Codebase Pull & Reindex for Transformational Queries ---
    let sql_upper = sql.trim().to_uppercase();
    let is_transformational = sql_upper.starts_with("INSERT") 
        || sql_upper.starts_with("UPDATE") 
        || sql_upper.starts_with("DELETE") 
        || sql_upper.starts_with("REPLACE") 
        || sql_upper.starts_with("DROP") 
        || sql_upper.starts_with("ALTER") 
        || sql_upper.starts_with("CREATE");

    if is_transformational {
        let repo_root = resolve_repo_root();
        
        // 1. Trigger Codebase Pull from AgentFS
        let agentfs_db_path = get_agentfs_db_path(&repo_root);
        if agentfs_db_path.exists() {
            if let Ok(agent_storage) = SqliteStorage::open(&agentfs_db_path).await {
                let _ = crate::core::agentfs::pull_from_agentfs(&agent_storage.conn, &repo_root, "/codebase").await;
            }
        }

        // 2. Reindex the CLI-Use-Tree Database (rlm.db)
        let tree_db_path = get_tree_db_path();
        if let Ok(mut tree_storage) = SqliteStorage::open(&tree_db_path).await {
            let dirs = vec![repo_root.clone()];
            let ignore = "";
            let extensions = "";
            
            // We spawn this so it doesn't block the immediate SQL return, but for simplicity we can await it
            // if we want to guarantee the index is fresh before returning. The prompt says "after every successful query".
            let embedder_box: Option<Box<dyn crate::embedding::Embedder>> = None;
            let _ = crate::core::indexer::index_directory(
                &mut tree_storage,
                embedder_box.as_deref(),
                &dirs,
                ignore,
                extensions,
                false, // embed
                false // force_rebuild
            ).await;
        }
    }
    // ----------------------------------------------------------------

    let mut json_rows = Vec::new();
    let col_count = sql_rows.column_count();
    let mut col_names = Vec::new();
    for idx in 0..col_count {
        if let Some(name) = sql_rows.column_name(idx) {
            col_names.push(name.to_string());
        } else {
            col_names.push(format!("col_{idx}"));
        }
    }

    while let Some(row) = sql_rows.next().await.map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
        let mut row_map = serde_json::Map::new();
        for (idx, name) in col_names.iter().enumerate() {
            let val = match row.get_value(idx as i32).map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
                libsql::Value::Null => serde_json::Value::Null,
                libsql::Value::Integer(i) => serde_json::Value::Number(serde_json::Number::from(i)),
                libsql::Value::Real(f) => serde_json::Value::Number(serde_json::Number::from_f64(f).unwrap_or_else(|| serde_json::Number::from(0))),
                libsql::Value::Text(s) => {
                    if s.trim().starts_with('[') || s.trim().starts_with('{') {
                        serde_json::from_str(&s).unwrap_or_else(|_| serde_json::Value::String(s))
                    } else {
                        serde_json::Value::String(s)
                    }
                }
                libsql::Value::Blob(_) => serde_json::Value::String("<blob>".to_string()),
            };
            row_map.insert(name.clone(), val);
        }
        json_rows.push(serde_json::Value::Object(row_map));
    }

    match format {
        OutputFormat::Text => {
            Ok(serde_json::to_string_pretty(&json_rows).unwrap_or_default() + "\n")
        }
        OutputFormat::Json | OutputFormat::Ndjson => {
            Ok(serde_json::to_string(&json_rows).unwrap_or_default())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn setup() -> (TempDir, std::path::PathBuf) {
        let temp_dir = TempDir::new().unwrap();
        let db_path = temp_dir.path().join("test.db");
        (temp_dir, db_path)
    }

    #[tokio::test]
    async fn test_cmd_init() {
        let (_temp_dir, db_path) = setup();
        let result = cmd_init(&db_path, false, 1536, OutputFormat::Text).await;
        assert!(result.is_ok());
        assert!(db_path.exists());
    }

    #[tokio::test]
    async fn test_cmd_init_already_exists() {
        let (_temp_dir, db_path) = setup();

        // First init
        cmd_init(&db_path, false, 1536, OutputFormat::Text).await.unwrap();

        // Second init should fail without force
        let result = cmd_init(&db_path, false, 1536, OutputFormat::Text).await;
        assert!(result.is_err());

        // With force should succeed
        let result = cmd_init(&db_path, true, 1536, OutputFormat::Text).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_cmd_status() {
        let (_temp_dir, db_path) = setup();
        cmd_init(&db_path, false, 1536, OutputFormat::Text).await.unwrap();

        let result = cmd_status(&db_path, OutputFormat::Text).await;
        assert!(result.is_ok());
        assert!(result.unwrap().contains("Buffers"));
    }

    #[tokio::test]
    async fn test_cmd_reset() {
        let (_temp_dir, db_path) = setup();
        cmd_init(&db_path, false, 1536, OutputFormat::Text).await.unwrap();

        // Without --yes should fail
        let result = cmd_reset(&db_path, false, OutputFormat::Text).await;
        assert!(result.is_err());

        // With --yes should succeed
        let result = cmd_reset(&db_path, true, OutputFormat::Text).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_cmd_add_buffer() {
        let (_temp_dir, db_path) = setup();
        cmd_init(&db_path, false, 1536, OutputFormat::Text).await.unwrap();

        let config = crate::cli::commands::search_index::add_buffer::types::PrepareAddBufferConfigOutput {
            name: "test-buffer".to_string(),
            content: Some("Hello, world!".to_string()),
        };
        let result = crate::cli::commands::search_index::add_buffer::cmd_add_buffer(
            &db_path,
            config,
            OutputFormat::Text,
        ).await;
        assert!(result.is_ok());
        assert!(result.unwrap().contains("test-buffer"));
    }

    #[tokio::test]
    async fn test_cmd_list_buffers() {
        let (_temp_dir, db_path) = setup();
        cmd_init(&db_path, false, 1536, OutputFormat::Text).await.unwrap();

        // Empty list
        let config_empty = crate::cli::commands::search_index::list_buffers::types::PrepareListBuffersConfigOutput {};
        let result = crate::cli::commands::search_index::list_buffers::cmd_list_buffers(&db_path, config_empty, OutputFormat::Text).await;
        assert!(result.is_ok());
        assert!(result.unwrap().contains("No buffers"));

        // Add a buffer
        let config_add = crate::cli::commands::search_index::add_buffer::types::PrepareAddBufferConfigOutput {
            name: "test".to_string(),
            content: Some("content".to_string()),
        };
        crate::cli::commands::search_index::add_buffer::cmd_add_buffer(&db_path, config_add, OutputFormat::Text).await.unwrap();

        let config_list = crate::cli::commands::search_index::list_buffers::types::PrepareListBuffersConfigOutput {};
        let result = crate::cli::commands::search_index::list_buffers::cmd_list_buffers(&db_path, config_list, OutputFormat::Text).await;
        assert!(result.is_ok());
        assert!(result.unwrap().contains("test"));
    }

    #[tokio::test]
    async fn test_cmd_variable() {
        let (_temp_dir, db_path) = setup();
        cmd_init(&db_path, false, 1536, OutputFormat::Text).await.unwrap();

        // Set variable
        let result = cmd_variable(&db_path, "key", Some("value"), false, OutputFormat::Text).await;
        assert!(result.is_ok());

        // Get variable
        let result = cmd_variable(&db_path, "key", None, false, OutputFormat::Text).await;
        assert!(result.is_ok());
        assert!(result.unwrap().contains("value"));

        // Delete variable
        let result = cmd_variable(&db_path, "key", None, true, OutputFormat::Text).await;
        assert!(result.is_ok());
    }

    #[test]
    fn test_truncate_str_short() {
        // String shorter than max_len should be returned as-is
        let result = truncate_str("hello", 10);
        assert_eq!(result, "hello");
    }

    #[test]
    fn test_truncate_str_exact() {
        // String exactly at max_len should be returned as-is
        let result = truncate_str("hello", 5);
        assert_eq!(result, "hello");
    }

    #[test]
    fn test_truncate_str_long() {
        // String longer than max_len should be truncated with ...
        let result = truncate_str("hello world", 8);
        assert_eq!(result, "hello...");
    }

    #[test]
    fn test_truncate_str_very_short_max() {
        // max_len <= 3 should just truncate without ellipsis
        let result = truncate_str("hello", 3);
        assert_eq!(result, "hel");
    }

    #[test]
    fn test_truncate_str_edge_case() {
        // max_len of 4 should show 1 char + ...
        let result = truncate_str("hello", 4);
        assert_eq!(result, "h...");
    }
}

use crate::cli::parser::{AgentFsCommands, KvSubcommands, FsSubcommands, ToolsSubcommands};

async fn cmd_agentfs(
    command: &AgentFsCommands,
    _format: OutputFormat,
) -> Result<String> {
    let db_path = get_agentfs_db_path(&resolve_repo_root());
    let storage = SqliteStorage::open(&db_path).await?;
    
    // We ensure the schema exists just in case
    storage.conn.execute_batch(r#"
        CREATE TABLE IF NOT EXISTS agentfs_sync_state (
            virtual_path TEXT PRIMARY KEY,
            host_mtime INTEGER,
            hash TEXT
        );
        CREATE TABLE IF NOT EXISTS fs_inode (
            ino INTEGER PRIMARY KEY,
            mode INTEGER NOT NULL,
            size INTEGER DEFAULT 0,
            atime INTEGER NOT NULL,
            mtime INTEGER NOT NULL,
            ctime INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS fs_dentry (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            parent_ino INTEGER NOT NULL,
            name TEXT NOT NULL,
            ino INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS fs_data (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            ino INTEGER NOT NULL,
            chunk_index INTEGER NOT NULL,
            data BLOB NOT NULL
        );
        CREATE TABLE IF NOT EXISTS agentfs_kv (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL,
            updated_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS agentfs_tools (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            started_at INTEGER NOT NULL,
            ended_at INTEGER NOT NULL,
            input TEXT NOT NULL,
            output TEXT NOT NULL
        );
    "#).await.map_err(|e| crate::error::StorageError::Database(format!("Failed to create agentfs tables: {e}")))?;

    // Helper closures inside cmd_agentfs for path resolution
    async fn resolve_path_to_ino(conn: &libsql::Connection, virtual_path: &str) -> Option<i64> {
        let segments: Vec<&str> = virtual_path.trim_start_matches('/').split('/').filter(|s| !s.is_empty()).collect();
        let mut parent_ino = 1;
        for name in segments {
            let mut stmt = conn.prepare("SELECT ino FROM fs_dentry WHERE parent_ino = ? AND name = ?").await.ok()?;
            let mut rows = stmt.query(libsql::params![parent_ino, name]).await.ok()?;
            if let Some(row) = rows.next().await.ok()? {
                parent_ino = row.get(0).ok()?;
            } else {
                return None;
            }
        }
        Some(parent_ino)
    }

    match command {
        AgentFsCommands::PushCodebase => {
            let host_dir = resolve_repo_root();
            crate::core::agentfs::push_to_agentfs(&storage.conn, &host_dir, "/codebase").await?;
            Ok("Codebase successfully pushed to AgentFS".to_string())
        }
        AgentFsCommands::PushObsidian => {
            let host_dir = std::path::PathBuf::from(std::env::var("OBSIDIAN_VAULT_PATH").unwrap_or_else(|_| ".".to_string()));
            crate::core::agentfs::push_to_agentfs(&storage.conn, &host_dir, "/obsidian").await?;
            Ok("Obsidian successfully pushed to AgentFS".to_string())
        }
        AgentFsCommands::PullCodebase => {
            let host_dir = resolve_repo_root();
            crate::core::agentfs::pull_from_agentfs(&storage.conn, &host_dir, "/codebase").await?;
            
            // AUTOMATIC REINDEX CHAINING
            let tree_db_path = get_tree_db_path();
            if let Ok(mut tree_storage) = SqliteStorage::open(&tree_db_path).await {
                let dirs = vec![host_dir];
                let _ = crate::core::indexer::index_directory(
                    &mut tree_storage,
                    None,
                    &dirs,
                    "",
                    "",
                    false,
                    true,
                ).await;
            }
            
            Ok("Codebase successfully pulled from AgentFS and search index updated".to_string())
        }
        AgentFsCommands::PullObsidian => {
            let host_dir = std::path::PathBuf::from(std::env::var("OBSIDIAN_VAULT_PATH").unwrap_or_else(|_| ".".to_string()));
            crate::core::agentfs::pull_from_agentfs(&storage.conn, &host_dir, "/obsidian").await?;
            Ok("Obsidian successfully pulled from AgentFS".to_string())
        }
        AgentFsCommands::Kv(kv_cmd) => {
            match kv_cmd {
                KvSubcommands::Set { key, value } => {
                    let ts = crate::io::unicode::current_timestamp() as i64;
                    let mut stmt = storage.conn.prepare("INSERT OR REPLACE INTO agentfs_kv (key, value, updated_at) VALUES (?, ?, ?)").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    stmt.execute(libsql::params![key.clone(), value.clone(), ts]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    Ok(format!("Successfully set key '{key}'"))
                }
                KvSubcommands::Get { key } => {
                    let mut stmt = storage.conn.prepare("SELECT value FROM agentfs_kv WHERE key = ?").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    let mut rows = stmt.query(libsql::params![key.clone()]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    if let Some(row) = rows.next().await.map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
                        let val: String = row.get(0).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        Ok(val)
                    } else {
                        Ok("".to_string())
                    }
                }
                KvSubcommands::Delete { key } => {
                    let mut stmt = storage.conn.prepare("DELETE FROM agentfs_kv WHERE key = ?").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    stmt.execute(libsql::params![key.clone()]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    Ok(format!("Deleted key '{key}'"))
                }
                KvSubcommands::List { prefix, limit } => {
                    let limit_val = (*limit).unwrap_or(100);
                    let mut rows = if let Some(p) = prefix {
                        let mut s = storage.conn.prepare("SELECT key, value FROM agentfs_kv WHERE key LIKE ? LIMIT ?").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        s.query(libsql::params![format!("{p}%"), limit_val as i64]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?
                    } else {
                        let mut s = storage.conn.prepare("SELECT key, value FROM agentfs_kv LIMIT ?").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        s.query(libsql::params![limit_val as i64]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?
                    };
                    let mut results = Vec::new();
                    while let Some(row) = rows.next().await.map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
                        let k: String = row.get(0).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let v: String = row.get(1).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        results.push(serde_json::json!({ "key": k, "value": v }));
                    }
                    Ok(serde_json::to_string_pretty(&results).unwrap_or_default())
                }
                KvSubcommands::Clear => {
                    storage.conn.execute("DELETE FROM agentfs_kv", ()).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    Ok("KV store cleared".to_string())
                }
            }
        }
        AgentFsCommands::Fs(fs_cmd) => {
            match fs_cmd {
                FsSubcommands::WriteFile { path, data } => {
                    let segments: Vec<&str> = path.trim_start_matches('/').split('/').filter(|s| !s.is_empty()).collect();
                    let current_time = crate::io::unicode::current_timestamp() as i64;
                    let content_bytes = data.as_bytes();
                    
                    storage.conn.execute("BEGIN IMMEDIATE", ()).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    
                    let mut tree_map = std::collections::HashMap::new();
                    let mut max_ino = 1;
                    let mut rows = storage.conn.query("SELECT parent_ino, name, ino FROM fs_dentry", ()).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    while let Some(row) = rows.next().await.map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
                        let parent_ino: i64 = row.get(0).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let name: String = row.get(1).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let ino: i64 = row.get(2).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        tree_map.insert((parent_ino, name), ino);
                        if ino > max_ino { max_ino = ino; }
                    }
                    
                    let mut parent_ino = 1;
                    for i in 0..segments.len() - 1 {
                        let name = segments[i];
                        let next_ino = if let Some(&ino) = tree_map.get(&(parent_ino, name.to_string())) {
                            ino
                        } else {
                            max_ino += 1;
                            let new_ino = max_ino;
                            tree_map.insert((parent_ino, name.to_string()), new_ino);
                            
                            let mut ins_dir = storage.conn.prepare("INSERT INTO fs_inode (ino, mode, atime, mtime, ctime) VALUES (?, 16877, ?, ?, ?)").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            ins_dir.execute(libsql::params![new_ino, current_time, current_time, current_time]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            
                            let mut ins_dentry = storage.conn.prepare("INSERT INTO fs_dentry (name, parent_ino, ino) VALUES (?, ?, ?)").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            ins_dentry.execute(libsql::params![name.to_string(), parent_ino, new_ino]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            new_ino
                        };
                        parent_ino = next_ino;
                    }
                    
                    let file_name = segments.last().ok_or_else(|| CommandError::ExecutionFailed("Invalid empty path".to_string()))?.to_string();
                    let file_ino = if let Some(&ino) = tree_map.get(&(parent_ino, file_name.clone())) {
                        ino
                    } else {
                        max_ino += 1;
                        let new_ino = max_ino;
                        tree_map.insert((parent_ino, file_name.clone()), new_ino);
                        
                        let mut ins_dentry = storage.conn.prepare("INSERT INTO fs_dentry (name, parent_ino, ino) VALUES (?, ?, ?)").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        ins_dentry.execute(libsql::params![file_name.clone(), parent_ino, new_ino]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        new_ino
                    };
                    
                    let mut ins_file = storage.conn.prepare("INSERT OR REPLACE INTO fs_inode (ino, mode, size, atime, mtime, ctime) VALUES (?, 33188, ?, ?, ?, ?)").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    ins_file.execute(libsql::params![file_ino, content_bytes.len() as i64, current_time, current_time, current_time]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    
                    let mut del_chunks = storage.conn.prepare("DELETE FROM fs_data WHERE ino = ?").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    del_chunks.execute(libsql::params![file_ino]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    
                    for (i, chunk) in content_bytes.chunks(4096).enumerate() {
                        let mut ins_chunk = storage.conn.prepare("INSERT INTO fs_data (ino, chunk_index, data) VALUES (?, ?, ?)").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        ins_chunk.execute(libsql::params![file_ino, i as i64, chunk.to_vec()]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    }
                    
                    storage.conn.execute("COMMIT", ()).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

                    // --- OPTION A AUTO-SYNC ON WRITE ---
                    let host_dir = resolve_repo_root();
                    crate::core::agentfs::pull_from_agentfs(&storage.conn, &host_dir, "/codebase").await?;
                    
                    let tree_db_path = get_tree_db_path();
                    if let Ok(mut tree_storage) = SqliteStorage::open(&tree_db_path).await {
                        let dirs = vec![host_dir];
                        let _ = crate::core::indexer::index_directory(
                            &mut tree_storage,
                            None,
                            &dirs,
                            "",
                            "",
                            false,
                            true,
                        ).await;
                    }
                    
                    Ok(format!("Successfully wrote virtual file '{path}' and synchronized codebase index."))
                }
                FsSubcommands::ReadFile { path } => {
                    if let Some(ino) = resolve_path_to_ino(&storage.conn, &path).await {
                        let mut content = Vec::new();
                        let mut chunks = storage.conn.prepare("SELECT data FROM fs_data WHERE ino = ? ORDER BY chunk_index ASC").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let mut res = chunks.query(libsql::params![ino]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        while let Some(row) = res.next().await.map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
                            let chunk: Vec<u8> = row.get(0).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            content.extend(chunk);
                        }
                        Ok(String::from_utf8_lossy(&content).to_string())
                    } else {
                        Err(CommandError::ExecutionFailed(format!("File not found: {path}")).into())
                    }
                }
                FsSubcommands::Mkdir { path } => {
                    let segments: Vec<&str> = path.trim_start_matches('/').split('/').filter(|s| !s.is_empty()).collect();
                    let current_time = crate::io::unicode::current_timestamp() as i64;
                    
                    storage.conn.execute("BEGIN IMMEDIATE", ()).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    
                    let mut tree_map = std::collections::HashMap::new();
                    let mut max_ino = 1;
                    let mut rows = storage.conn.query("SELECT parent_ino, name, ino FROM fs_dentry", ()).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    while let Some(row) = rows.next().await.map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
                        let parent_ino: i64 = row.get(0).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let name: String = row.get(1).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let ino: i64 = row.get(2).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        tree_map.insert((parent_ino, name), ino);
                        if ino > max_ino { max_ino = ino; }
                    }
                    
                    let mut parent_ino = 1;
                    for name in segments {
                        let next_ino = if let Some(&ino) = tree_map.get(&(parent_ino, name.to_string())) {
                            ino
                        } else {
                            max_ino += 1;
                            let new_ino = max_ino;
                            tree_map.insert((parent_ino, name.to_string()), new_ino);
                            
                            let mut ins_dir = storage.conn.prepare("INSERT INTO fs_inode (ino, mode, atime, mtime, ctime) VALUES (?, 16877, ?, ?, ?)").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            ins_dir.execute(libsql::params![new_ino, current_time, current_time, current_time]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            
                            let mut ins_dentry = storage.conn.prepare("INSERT INTO fs_dentry (name, parent_ino, ino) VALUES (?, ?, ?)").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            ins_dentry.execute(libsql::params![name.to_string(), parent_ino, new_ino]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            new_ino
                        };
                        parent_ino = next_ino;
                    }
                    
                    storage.conn.execute("COMMIT", ()).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    Ok(format!("Successfully created virtual directory '{path}'"))
                }
                FsSubcommands::Readdir { path } => {
                    if let Some(parent_ino) = resolve_path_to_ino(&storage.conn, &path).await {
                        let mut stmt = storage.conn.prepare("SELECT name FROM fs_dentry WHERE parent_ino = ?").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let mut rows = stmt.query(libsql::params![parent_ino]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let mut names = Vec::new();
                        while let Some(row) = rows.next().await.map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
                            let name: String = row.get(0).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            names.push(name);
                        }
                        Ok(serde_json::to_string_pretty(&names).unwrap_or_default())
                    } else {
                        Err(CommandError::ExecutionFailed(format!("Directory not found: {path}")).into())
                    }
                }
                FsSubcommands::Stat { path } => {
                    if let Some(ino) = resolve_path_to_ino(&storage.conn, &path).await {
                        let mut stmt = storage.conn.prepare("SELECT size, mtime FROM fs_inode WHERE ino = ?").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let mut rows = stmt.query(libsql::params![ino]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        if let Some(row) = rows.next().await.map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
                            let size: i64 = row.get(0).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            let mtime: i64 = row.get(1).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            Ok(format!("Size: {size} bytes, Modified: {mtime}"))
                        } else {
                            Ok("".to_string())
                        }
                    } else {
                        Err(CommandError::ExecutionFailed(format!("Path not found: {path}")).into())
                    }
                }
                FsSubcommands::Exists { path } => {
                    let exists = resolve_path_to_ino(&storage.conn, &path).await.is_some();
                    Ok(exists.to_string())
                }
                FsSubcommands::Rm { path } => {
                    if let Some(ino) = resolve_path_to_ino(&storage.conn, &path).await {
                        storage.conn.execute("DELETE FROM fs_inode WHERE ino = ?", libsql::params![ino]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        storage.conn.execute("DELETE FROM fs_dentry WHERE ino = ?", libsql::params![ino]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        storage.conn.execute("DELETE FROM fs_data WHERE ino = ?", libsql::params![ino]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        Ok(format!("Removed {path}"))
                    } else {
                        Err(CommandError::ExecutionFailed(format!("Path not found: {path}")).into())
                    }
                }
                FsSubcommands::Rename { old_path, new_path } => {
                    if let Some(ino) = resolve_path_to_ino(&storage.conn, &old_path).await {
                        let new_segments: Vec<&str> = new_path.trim_start_matches('/').split('/').filter(|s| !s.is_empty()).collect();
                        let new_file_name = new_segments.last().ok_or_else(|| CommandError::ExecutionFailed("Invalid rename destination path".to_string()))?.to_string();
                        
                        let mut stmt = storage.conn.prepare("UPDATE fs_dentry SET name = ? WHERE ino = ?").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        stmt.execute(libsql::params![new_file_name, ino]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        Ok(format!("Successfully renamed virtual path '{old_path}' to '{new_path}'"))
                    } else {
                        Err(CommandError::ExecutionFailed(format!("Source path not found: {old_path}")).into())
                    }
                }
                FsSubcommands::CopyFile { src, dest } => {
                    if let Some(src_ino) = resolve_path_to_ino(&storage.conn, &src).await {
                        let segments: Vec<&str> = dest.trim_start_matches('/').split('/').filter(|s| !s.is_empty()).collect();
                        let current_time = crate::io::unicode::current_timestamp() as i64;
                        
                        storage.conn.execute("BEGIN IMMEDIATE", ()).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        
                        let mut tree_map = std::collections::HashMap::new();
                        let mut max_ino = 1;
                        let mut rows = storage.conn.query("SELECT parent_ino, name, ino FROM fs_dentry", ()).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        while let Some(row) = rows.next().await.map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
                            let parent_ino: i64 = row.get(0).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            let name: String = row.get(1).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            let ino: i64 = row.get(2).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            tree_map.insert((parent_ino, name), ino);
                            if ino > max_ino { max_ino = ino; }
                        }
                        
                        let mut parent_ino = 1;
                        for i in 0..segments.len() - 1 {
                            let name = segments[i];
                            let next_ino = if let Some(&ino) = tree_map.get(&(parent_ino, name.to_string())) {
                                ino
                            } else {
                                max_ino += 1;
                                let new_ino = max_ino;
                                tree_map.insert((parent_ino, name.to_string()), new_ino);
                                
                                let mut ins_dir = storage.conn.prepare("INSERT INTO fs_inode (ino, mode, atime, mtime, ctime) VALUES (?, 16877, ?, ?, ?)").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                                ins_dir.execute(libsql::params![new_ino, current_time, current_time, current_time]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                                
                                let mut ins_dentry = storage.conn.prepare("INSERT INTO fs_dentry (name, parent_ino, ino) VALUES (?, ?, ?)").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                                ins_dentry.execute(libsql::params![name.to_string(), parent_ino, new_ino]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                                new_ino
                            };
                            parent_ino = next_ino;
                        }
                        
                        let file_name = segments.last().ok_or_else(|| CommandError::ExecutionFailed("Invalid copy destination".to_string()))?.to_string();
                        let file_ino = if let Some(&ino) = tree_map.get(&(parent_ino, file_name.clone())) {
                            ino
                        } else {
                            max_ino += 1;
                            let new_ino = max_ino;
                            tree_map.insert((parent_ino, file_name.clone()), new_ino);
                            
                            let mut ins_dentry = storage.conn.prepare("INSERT INTO fs_dentry (name, parent_ino, ino) VALUES (?, ?, ?)").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            ins_dentry.execute(libsql::params![file_name.clone(), parent_ino, new_ino]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                            new_ino
                        };
                        
                        // Copy inode and data completely via SQL queries
                        storage.conn.execute("INSERT OR REPLACE INTO fs_inode (ino, mode, size, atime, mtime, ctime) SELECT ?, mode, size, atime, mtime, ctime FROM fs_inode WHERE ino = ?", libsql::params![file_ino, src_ino]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        
                        let mut del_chunks = storage.conn.prepare("DELETE FROM fs_data WHERE ino = ?").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        del_chunks.execute(libsql::params![file_ino]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        
                        storage.conn.execute("INSERT INTO fs_data (ino, chunk_index, data) SELECT ?, chunk_index, data FROM fs_data WHERE ino = ?", libsql::params![file_ino, src_ino]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        
                        storage.conn.execute("COMMIT", ()).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;

                        // Sync to host disk & index
                        let host_dir = resolve_repo_root();
                        crate::core::agentfs::pull_from_agentfs(&storage.conn, &host_dir, "/codebase").await?;
                        
                        let tree_db_path = get_tree_db_path();
                        if let Ok(mut tree_storage) = SqliteStorage::open(&tree_db_path).await {
                            let dirs = vec![host_dir];
                            let _ = crate::core::indexer::index_directory(
                                &mut tree_storage,
                                None,
                                &dirs,
                                "",
                                "",
                                false,
                                true,
                            ).await;
                        }

                        Ok(format!("Successfully copied virtual file '{src}' to '{dest}'"))
                    } else {
                        Err(CommandError::ExecutionFailed(format!("Source path not found: {src}")).into())
                    }
                }
            }
        }
        AgentFsCommands::Tools(tools_cmd) => {
            match tools_cmd {
                ToolsSubcommands::Record { name, input, output } => {
                    let id = format!("call_{}", crate::io::unicode::current_timestamp());
                    let ts = crate::io::unicode::current_timestamp() as i64;
                    let mut stmt = storage.conn.prepare("INSERT INTO agentfs_tools (id, name, started_at, ended_at, input, output) VALUES (?, ?, ?, ?, ?, ?)").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    stmt.execute(libsql::params![id.clone(), name.clone(), ts, ts, input.clone(), output.clone()]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    Ok(format!("Recorded tool invocation with ID '{id}'"))
                }
                ToolsSubcommands::List { name, limit } => {
                    let limit_val = (*limit).unwrap_or(100);
                    let mut rows = if let Some(n) = name {
                        let mut s = storage.conn.prepare("SELECT id, name, started_at, ended_at FROM agentfs_tools WHERE name = ? ORDER BY started_at DESC LIMIT ?").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        s.query(libsql::params![n.clone(), limit_val as i64]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?
                    } else {
                        let mut s = storage.conn.prepare("SELECT id, name, started_at, ended_at FROM agentfs_tools ORDER BY started_at DESC LIMIT ?").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        s.query(libsql::params![limit_val as i64]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?
                    };
                    let mut results = Vec::new();
                    while let Some(row) = rows.next().await.map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
                        let id: String = row.get(0).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let n: String = row.get(1).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let s_at: i64 = row.get(2).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let e_at: i64 = row.get(3).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        results.push(serde_json::json!({ "id": id, "name": n, "started_at": s_at, "ended_at": e_at }));
                    }
                    Ok(serde_json::to_string_pretty(&results).unwrap_or_default())
                }
                ToolsSubcommands::Get { id } => {
                    let mut stmt = storage.conn.prepare("SELECT id, name, started_at, ended_at, input, output FROM agentfs_tools WHERE id = ?").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    let mut rows = stmt.query(libsql::params![id.clone()]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    if let Some(row) = rows.next().await.map_err(|e| crate::error::StorageError::Database(e.to_string()))? {
                        let r_id: String = row.get(0).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let r_name: String = row.get(1).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let s_at: i64 = row.get(2).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let e_at: i64 = row.get(3).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let input: String = row.get(4).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        let output: String = row.get(5).map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                        
                        let json = serde_json::json!({
                            "id": r_id,
                            "name": r_name,
                            "started_at": s_at,
                            "ended_at": e_at,
                            "input": serde_json::from_str::<serde_json::Value>(&input).unwrap_or_else(|_| serde_json::Value::String(input)),
                            "output": serde_json::from_str::<serde_json::Value>(&output).unwrap_or_else(|_| serde_json::Value::String(output))
                        });
                        Ok(serde_json::to_string_pretty(&json).unwrap_or_default())
                    } else {
                        Err(CommandError::ExecutionFailed(format!("Tool record not found: {id}")).into())
                    }
                }
                ToolsSubcommands::Delete { id } => {
                    let mut stmt = storage.conn.prepare("DELETE FROM agentfs_tools WHERE id = ?").await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    stmt.execute(libsql::params![id.clone()]).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    Ok(format!("Deleted tool record '{id}'"))
                }
                ToolsSubcommands::Clear => {
                    storage.conn.execute("DELETE FROM agentfs_tools", ()).await.map_err(|e| crate::error::StorageError::Database(e.to_string()))?;
                    Ok("Tool invocation history cleared".to_string())
                }
            }
        }
    }
}

pub mod search_index;
pub mod retrieval;
pub mod inference;
pub mod reporting;
pub mod obsidian_graph;
pub mod host_tree;
pub mod session;
pub mod agentfs;
