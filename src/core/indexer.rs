use crate::chunking::{ChunkerMetadata, create_chunker};
use crate::core::{Buffer, Chunk};
use crate::embedding::Embedder;
use crate::error::Result;
use crate::io::read_file;
use crate::search::embed_buffer_chunks;
use crate::storage::{SqliteStorage, Storage};
use crate::ast_explorer::extractor::extract_signatures_and_imports;
use crate::ast_explorer::resolver::resolve_import;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use ignore::WalkBuilder;
use indicatif::{ProgressBar, ProgressStyle};

struct DiscoveredBuffer {
    content: String,
    signatures: Option<String>,
    dependencies: Option<Vec<String>>,
    internal_blocks: Option<Vec<String>>,
    roles: Option<Vec<String>>,
}

fn is_strategic_path(path: &Path, repo_root: &Path) -> bool {
    let rel_path = match path.strip_prefix(repo_root) {
        Ok(p) => p,
        Err(_) => return false,
    };
    
    let components: Vec<&str> = rel_path.components()
        .filter_map(|c| c.as_os_str().to_str())
        .collect();
        
    if components.is_empty() {
        return false;
    }
    
    // Check if it belongs to apps/api, apps/pericia-marketing, or apps/pericia-dashboard
    if components[0] == "apps" && components.len() > 1 {
        let app_name = components[1];
        if app_name == "api" || app_name == "pericia-marketing" || app_name == "pericia-dashboard" {
            return true;
        }
    }
    
    // Check if it belongs to packages/core-*, packages/db, or packages/tracking
    if components[0] == "packages" && components.len() > 1 {
        let pkg_name = components[1];
        if pkg_name.starts_with("core-") || pkg_name == "db" || pkg_name == "tracking" {
            return true;
        }
    }
    
    false
}

fn post_process_chunks(chunks: &mut [Chunk], text: &str, buf: &DiscoveredBuffer) {
    for chunk in chunks {
        // Calculate line range from byte range
        let line_start = text[..chunk.byte_range.start.min(text.len())].chars().filter(|&c| c == '\n').count();
        let line_end = text[..chunk.byte_range.end.min(text.len())].chars().filter(|&c| c == '\n').count();
        chunk.metadata.line_range = Some(line_start..line_end);

        // Compute content hash
        chunk.compute_hash();

        // Set custom metadata
        let custom_json = serde_json::json!({
            "roles": buf.roles.clone(),
            "dependencies": buf.dependencies.clone(),
        });
        chunk.metadata.custom = Some(custom_json.to_string());
    }
}

/// Statistics of the indexing operation.
#[derive(Debug, Clone, Default)]
pub struct IndexStats {
    /// Number of files that were completely new and added to the index.
    pub files_added: usize,
    /// Number of existing files that were modified and updated.
    pub files_updated: usize,
    /// Number of files that were unchanged and skipped.
    pub files_skipped: usize,
    /// Total number of chunk embeddings generated.
    pub total_chunks_embedded: usize,
}

/// Indexes a directory in 3 highly-optimized, deterministic passes:
/// 1. Discovery & AST Analysis: Extracts files, signatures, and forward imports using `oxc`
/// 2. Graph Inversion: Computes backward dependents in memory
/// 3. Vectorization & Database Storage: Generates context summaries/embeddings and saves all buffers & chunks
pub async fn index_directory(
    storage: &mut SqliteStorage,
    embedder: Option<&dyn Embedder>,
    dirs: &[PathBuf],
    ignore_list: &str,
    extensions_list: &str,
    embed: bool,
    force_rebuild: bool,
) -> Result<IndexStats> {
    let mut ignores: Vec<&str> = ignore_list.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    
    // Hardcode the core workspace ignores to prevent indexing of zipfy-sdk, tooling, node_modules etc.
    let hardcoded = vec![
        "node_modules", "dist", ".turbo", ".next", "target", "build", ".git", ".cli-use", 
        "zipfy-sdk", "tooling-prompt-factory", "docs", "api-collection"
    ];
    for h in hardcoded {
        if !ignores.contains(&h) {
            ignores.push(h);
        }
    }

    let exts: Vec<&str> = extensions_list.split(',').map(|s| s.trim()).collect();

    let semantic_chunker = create_chunker("semantic")?;
    let oxc_chunker = create_chunker("oxc_ts")?;
    let meta = ChunkerMetadata::with_size_and_overlap(1500, 200);

    if dirs.is_empty() {
        return Ok(IndexStats::default());
    }

    let repo_root = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));

    // Pre-fetch existing buffers to avoid N+1 queries during Pass 3
    let existing_buffers = storage.list_buffers().await?;
    let buffer_map: HashMap<PathBuf, Buffer> = existing_buffers
        .into_iter()
        .filter_map(|b| b.source.clone().map(|s| (s, b)))
        .collect();

    // =========================================================================
    // PASS 1: SYSTEM DISCOVERY & DETAILED AST ANALYSIS
    // =========================================================================
    println!("🔍 Phase 1/3: Parsing codebase AST structures & direct imports...");
    let mut builder = WalkBuilder::new(&dirs[0]);
    for d in &dirs[1..] {
        builder.add(d);
    }
    builder.hidden(true);
    let walker = builder.build();

    let mut discovered_buffers: HashMap<PathBuf, DiscoveredBuffer> = HashMap::new();

    for result in walker {
        if let Ok(entry) = result {
            if entry.file_type().map_or(false, |ft| ft.is_file()) {
                let path = entry.path();
                
                if !is_strategic_path(path, &repo_root) {
                    continue;
                }
                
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

                if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    if exts.contains(&ext) {
                        if let Ok(content) = read_file(path) {
                            let mut buffer = Buffer::from_file(path.to_path_buf(), content.clone());
                            buffer.compute_hash();

                            let mut signatures = None;
                            let mut dependencies = None;
                            let mut internal_blocks = None;
                            let mut roles = None;

                            // Run oxc AST parser on JS/TS files
                            if ext == "ts" || ext == "tsx" || ext == "js" || ext == "jsx" {
                                let analysis = extract_signatures_and_imports(path, &content);
                                
                                signatures = Some(analysis.signatures.into_owned());
                                internal_blocks = Some(analysis.internal_blocks);
                                roles = Some(analysis.architectural_roles.iter().map(|&r| r.to_string()).collect());

                                // Resolve direct imports to relative monorepo paths
                                let mut resolved_deps = Vec::new();
                                for imp in &analysis.imports {
                                    if let Some(resolved_path) = resolve_import(path.to_str().unwrap(), imp, &repo_root) {
                                        if let Ok(rel_path) = resolved_path.strip_prefix(&repo_root) {
                                            resolved_deps.push(rel_path.to_string_lossy().to_string());
                                        } else {
                                            resolved_deps.push(resolved_path.to_string_lossy().to_string());
                                        }
                                    }
                                }
                                if !resolved_deps.is_empty() {
                                    dependencies = Some(resolved_deps);
                                }
                            }

                            discovered_buffers.insert(path.to_path_buf(), DiscoveredBuffer {
                                content,
                                signatures,
                                dependencies,
                                internal_blocks,
                                roles,
                            });
                        }
                    }
                }
            }
        }
    }

    let total_files = discovered_buffers.len();
    println!("Found {} codebase files.", total_files);

    if total_files == 0 {
        return Ok(IndexStats::default());
    }

    // =========================================================================
    // PASS 2: GRAPH INVERSION (Calculate backward dependents / "who imports me")
    // =========================================================================
    println!("🔗 Phase 2/3: Generating bidirectional dependency graph in memory...");
    let mut dependents_map: HashMap<String, Vec<String>> = HashMap::new();

    for (path, buf) in &discovered_buffers {
        let rel_path = path.strip_prefix(&repo_root).unwrap_or(path).to_string_lossy().to_string();
        if let Some(ref deps) = buf.dependencies {
            for dep in deps {
                dependents_map.entry(dep.clone())
                    .or_default()
                    .push(rel_path.clone());
            }
        }
    }

    // =========================================================================
    // PASS 3: VECTORIZATION & DB STORAGE (Incremental caching preserved)
    // =========================================================================
    println!("📦 Phase 3/3: Embedding architectural contexts and storing chunks...");
    
    // First, run safety check across all pending changes if not force_rebuild
    let mut total_pending_changes = 0;
    for (path, buf) in &discovered_buffers {
        let mut is_changed = true;
        if !force_rebuild {
            if let Some(existing_buffer) = buffer_map.get(path) {
                let mut temp_buffer = Buffer::from_file(path.clone(), buf.content.clone());
                temp_buffer.compute_hash();
                if existing_buffer.metadata.content_hash == temp_buffer.metadata.content_hash && existing_buffer.context_embedding.is_some() {
                    is_changed = false;
                }
            }
        } else {
            is_changed = true;
        }
        if is_changed {
            total_pending_changes += 1;
        }
    }

    if total_pending_changes > 200 && !force_rebuild {
        return Err(crate::error::Error::Config {
            message: format!(
                "update-workspace safety limit exceeded. {} files require embeddings, but the maximum allowed for partial updates is 200. Please run 'rebuild-workspace --force' to execute a full embedding generation.",
                total_pending_changes
            ),
        });
    }

    let pb = ProgressBar::new(total_files as u64);
    pb.set_style(
        ProgressStyle::with_template("[{elapsed_precise}] {bar:40.cyan/blue} {pos:>7}/{len:7} {msg}")
            .unwrap()
            .progress_chars("##-")
    );

    let mut stats = IndexStats::default();

    for (path, buf) in discovered_buffers {
        let filename = path.file_name().and_then(|f| f.to_str()).unwrap_or("file");
        let rel_path = path.strip_prefix(&repo_root).unwrap_or(&path).to_string_lossy().to_string();
        
        pb.set_message(format!("Indexing {filename}"));

        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let active_chunker = match ext {
            "ts" | "tsx" | "js" | "jsx" => &oxc_chunker,
            _ => &semantic_chunker,
        };

        // Construct the Ultimate "Architectural Summary" String for the file context embedding
        let dependents = dependents_map.get(&rel_path).cloned().unwrap_or_default();
        let mut context_summary = format!("File: {}\n", rel_path);
        
        if let Some(ref roles) = buf.roles {
            if !roles.is_empty() {
                context_summary.push_str(&format!("Roles: {}\n", roles.join(", ")));
            }
        }
        if let Some(ref deps) = buf.dependencies {
            if !deps.is_empty() {
                context_summary.push_str("\nFiles I Import (Dependencies):\n");
                for d in deps {
                    context_summary.push_str(&format!("- {}\n", d));
                }
            }
        }
        if !dependents.is_empty() {
            context_summary.push_str("\nFiles That Import Me (Dependents):\n");
            for d in &dependents {
                context_summary.push_str(&format!("- {}\n", d));
            }
        }
        if let Some(ref blocks) = buf.internal_blocks {
            if !blocks.is_empty() {
                context_summary.push_str("\nInternal Blocks:\n");
                for b in blocks {
                    context_summary.push_str(&format!("- {}\n", b));
                }
            }
        }
        if let Some(ref sigs) = buf.signatures {
            if !sigs.is_empty() {
                context_summary.push_str("\nExported Signatures:\n");
                context_summary.push_str(sigs);
                context_summary.push('\n');
            }
        }

        // Generate context embedding if requested
        let mut context_embedding = None;
        let mut can_skip_context_embedding = false;

        if !force_rebuild {
            if let Some(existing_buffer) = buffer_map.get(&path) {
                // Compute a temporary hash of the content to check if it's identical
                let mut temp_buffer = Buffer::from_file(path.clone(), buf.content.clone());
                temp_buffer.compute_hash();
                if existing_buffer.metadata.content_hash == temp_buffer.metadata.content_hash {
                    if let Some(ref existing_embed) = existing_buffer.context_embedding {
                        context_embedding = Some(existing_embed.clone());
                        can_skip_context_embedding = true;
                    }
                }
            }
        }

        if embed && !can_skip_context_embedding {
            if let Some(ref e) = embedder {
                // Apply Qwen3-Embedding codebase summary instruction
                let prefixed_summary = format!("Instruct: Given a codebase summary, represent it for a code search engine.\nQuery:\n{}", context_summary);
                if let Ok(vec) = e.embed(&prefixed_summary).await {
                    context_embedding = Some(vec);
                }
            }
        }

        // Create Buffer object to update
        let mut new_buffer = Buffer::from_file(path.clone(), buf.content.clone());
        new_buffer.dependencies = buf.dependencies.clone();
        new_buffer.dependents = Some(dependents);
        new_buffer.internal_blocks = buf.internal_blocks.clone();
        new_buffer.roles = buf.roles.clone();
        new_buffer.context_embedding = context_embedding;
        new_buffer.compute_hash();

        new_buffer.metadata.content_type = path.extension().and_then(|e| e.to_str()).map(|s| s.to_string());
        new_buffer.metadata.line_count = Some(buf.content.lines().count());

        if let Some(existing_buffer) = buffer_map.get(&path) {
            let id = existing_buffer.id.unwrap();

            // Skip chunking & chunk-level embedding if file content hash matches and we already have required embeddings!
            let has_required_embeddings = !embed || existing_buffer.context_embedding.is_some();
            if !force_rebuild && existing_buffer.metadata.content_hash == new_buffer.metadata.content_hash && has_required_embeddings {
                // However, update the buffer metadata (dependencies, dependents) so the graph stays fresh
                new_buffer.id = Some(id);
                new_buffer.metadata.chunk_count = existing_buffer.metadata.chunk_count;
                storage.update_buffer(&new_buffer).await?;
                stats.files_skipped += 1;
                pb.inc(1);
                continue;
            }

            storage.delete_chunks(id).await?;

            let mut chunks = active_chunker.chunk(id, &buf.content, Some(&meta))?;
            post_process_chunks(&mut chunks, &buf.content, &buf);

            new_buffer.id = Some(id);
            new_buffer.metadata.chunk_count = Some(chunks.len());
            storage.update_buffer(&new_buffer).await?;

            stats.files_updated += 1;
            storage.add_chunks(id, &chunks).await?;

            if embed {
                if let Some(e) = embedder {
                    stats.total_chunks_embedded += embed_buffer_chunks(storage, e, id).await?;
                }
            }
        } else {
            // New Buffer
            let id = storage.add_buffer(&new_buffer).await?;
            let mut chunks = active_chunker.chunk(id, &buf.content, Some(&meta))?;
            post_process_chunks(&mut chunks, &buf.content, &buf);

            new_buffer.id = Some(id);
            new_buffer.metadata.chunk_count = Some(chunks.len());
            storage.update_buffer(&new_buffer).await?;

            stats.files_added += 1;
            storage.add_chunks(id, &chunks).await?;

            if embed {
                if let Some(e) = embedder {
                    stats.total_chunks_embedded += embed_buffer_chunks(storage, e, id).await?;
                }
            }
        }
        pb.inc(1);
    }

    pb.finish_with_message("Workspace indexing complete!");
    Ok(stats)
}
