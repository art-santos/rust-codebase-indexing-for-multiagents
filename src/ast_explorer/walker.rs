use std::path::{Path, PathBuf};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::fs;
use rayon::prelude::*;
use crate::ast_explorer::resolver::{resolve_import, is_ignored};
use crate::ast_explorer::extractor::extract_signatures_and_imports;

/// Walks directories, parses files, and recursively explores dependencies up to a specific depth.
///
/// This uses the `ignore` crate to safely walk target directories (respecting `.gitignore`),
/// and `rayon` to perform breadth-first parallel AST parsing of all discovered files.
///
/// # Panics
/// 
/// This function relies heavily on `Arc<Mutex<...>>` for aggregating results across multiple
/// parallel CPU threads. It will panic (`.unwrap()`) if any worker thread panics, which
/// poisons the shared Mutex lock.
pub fn walk_and_extract(
    files: &[String],
    depth: usize,
    raw_code: bool,
    dependencies_only: bool,
    dependents_map: &std::collections::HashMap<String, Vec<String>>,
    repo_root: &Path,
) -> Vec<String> {
    let mut current_stage = HashSet::new();
    let mut visited = HashSet::new();

    for f in files {
        let path = Path::new(f);
        let path = if path.is_absolute() {
            path.to_path_buf()
        } else {
            repo_root.join(path)
        };

        if path.is_dir() {
            let walker = ignore::WalkBuilder::new(&path)
                .hidden(true)
                .git_ignore(true)
                .build();

            for result in walker {
                if let Ok(entry) = result {
                    if entry.file_type().map_or(false, |ft| ft.is_file()) {
                        let p = entry.path();
                        if let Some(ext) = p.extension() {
                            if ext == "ts" || ext == "tsx" {
                                if let Ok(canon) = fs::canonicalize(p) {
                                    if !is_ignored(&canon) {
                                        current_stage.insert(canon);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else {
            if let Ok(canon) = fs::canonicalize(&path) {
                if !is_ignored(&canon) {
                    current_stage.insert(canon);
                }
            }
        }
    }

    let results = Arc::new(Mutex::new(Vec::new()));
    let cache = Arc::new(Mutex::new(crate::ast_explorer::cache::Cache::load(repo_root)));

    for _ in 0..=depth {
        if current_stage.is_empty() {
            break;
        }

        let stage_files: Vec<PathBuf> = current_stage.difference(&visited).cloned().collect();
        for f in &stage_files {
            visited.insert(f.clone());
        }

        let next_stage = Arc::new(Mutex::new(HashSet::new()));

        stage_files.par_iter().for_each(|file_path| {
            if let Ok(source) = fs::read_to_string(file_path) {
                let analysis = extract_signatures_and_imports(file_path, &source);
                let signatures = &analysis.signatures;
                let imports = &analysis.imports;

                if !signatures.is_empty() || raw_code {
                    let relative_path = file_path.strip_prefix(repo_root).unwrap_or(file_path).to_string_lossy().to_string();
                    
                    let mut deps_xml = String::new();
                    deps_xml.push_str("  <dependencies>\n");
                    for imp in imports {
                        if let Some(resolved) = resolve_import(file_path.to_str().unwrap(), imp, repo_root) {
                            if let Ok(canon) = fs::canonicalize(resolved) {
                                let rel_path = canon.strip_prefix(repo_root).unwrap_or(&canon).to_string_lossy().to_string();
                                deps_xml.push_str(&format!("    <dependency path=\"{}\" />\n", rel_path));
                            } else {
                                deps_xml.push_str(&format!("    <dependency import=\"{}\" />\n", imp));
                            }
                        } else {
                            deps_xml.push_str(&format!("    <dependency import=\"{}\" />\n", imp));
                        }
                    }
                    deps_xml.push_str("  </dependencies>");

                    let mut dependents_xml = String::new();
                    if let Some(deps) = dependents_map.get(&relative_path) {
                        dependents_xml.push_str("  <dependents>\n");
                        for dep in deps {
                            dependents_xml.push_str(&format!("    <dependent path=\"{}\" />\n", dep));
                        }
                        dependents_xml.push_str("  </dependents>");
                    } else {
                        dependents_xml.push_str("  <dependents />");
                    }

                    let formatted = if dependencies_only {
                        format!(
                            "<file path=\"{}\">\n{}\n{}\n</file>",
                            relative_path, deps_xml, dependents_xml
                        )
                    } else if raw_code {
                        format!(
                            "<file path=\"{}\">\n{}\n{}\n<![CDATA[\n{}\n]]>\n</file>",
                            relative_path, deps_xml, dependents_xml, source
                        )
                    } else {
                        // Check cache
                        let sig_hash = crate::ast_explorer::cache::Cache::calculate_hash(signatures);
                        let mut cached_entry = None;
                        {
                            let lock = cache.lock().unwrap();
                            if let Some(entry) = lock.entries.get(&relative_path) {
                                cached_entry = Some(entry.clone());
                            }
                        }

                        if let Some(entry) = cached_entry {
                            if entry.signature_hash == sig_hash {
                                format!(
                                    "<file path=\"{}\" status=\"unchanged\">\n{}\n{}\n</file>",
                                    relative_path, deps_xml, dependents_xml
                                )
                            } else {
                                let diff_res = crate::ast_explorer::differ::compute_diff(&entry.signature, signatures, &relative_path);
                                if diff_res.has_changes {
                                    format!(
                                        "<file path=\"{}\" status=\"modified\">\n{}\n{}\n<![CDATA[\n{}\n]]>\n</file>",
                                        relative_path, deps_xml, dependents_xml, diff_res.diff
                                    )
                                } else {
                                    format!(
                                        "<file path=\"{}\" status=\"unchanged\">\n{}\n{}\n</file>",
                                        relative_path, deps_xml, dependents_xml
                                    )
                                }
                            }
                        } else {
                            format!(
                                "<file path=\"{}\">\n{}\n{}\n<![CDATA[\n{}\n]]>\n</file>",
                                relative_path, deps_xml, dependents_xml, signatures
                            )
                        }
                    };

                    // Update cache entry if not raw_code
                    if !raw_code && !dependencies_only {
                        let mut lock = cache.lock().unwrap();
                        let sig_hash = crate::ast_explorer::cache::Cache::calculate_hash(signatures);
                        lock.entries.insert(relative_path, crate::ast_explorer::cache::CacheEntry {
                            signature_hash: sig_hash,
                            signature: signatures.clone().into_owned(),
                        });
                    }

                    results.lock().unwrap().push(formatted);
                }

                let mut local_next = HashSet::new();
                for imp in imports {
                    if let Some(resolved) = resolve_import(file_path.to_str().unwrap(), imp, repo_root) {
                        if let Ok(canon) = fs::canonicalize(resolved) {
                            if !is_ignored(&canon) {
                                local_next.insert(canon);
                            }
                        }
                    }
                }
                
                next_stage.lock().unwrap().extend(local_next);
            }
        });

        current_stage = next_stage.lock().unwrap().clone();
    }

    // Save cache
    cache.lock().unwrap().save(repo_root).ok();

    let final_results = results.lock().unwrap();
    final_results.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use std::fs::File;
    use std::io::Write;

    #[test]
    fn test_walk_directory() {
        let dir = tempdir().unwrap();
        let repo_root = dir.path();
        
        let src_dir = repo_root.join("src");
        fs::create_dir(&src_dir).unwrap();
        
        let mut file1 = File::create(src_dir.join("index.ts")).unwrap();
        writeln!(file1, "export interface Foo {{}}").unwrap();
        
        // This should be ignored
        let node_modules = repo_root.join("node_modules");
        fs::create_dir(&node_modules).unwrap();
        let mut file2 = File::create(node_modules.join("bad.ts")).unwrap();
        writeln!(file2, "export interface Bad {{}}").unwrap();

        let results = walk_and_extract(
            &[src_dir.to_string_lossy().into_owned()],
            0,
            false,
            false,
            &std::collections::HashMap::new(),
            repo_root
        );

        assert_eq!(results.len(), 1);
        assert!(results[0].contains("export interface Foo {}"));
        assert!(!results[0].contains("Bad"));
    }
}
