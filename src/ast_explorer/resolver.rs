use std::path::{Path, PathBuf};

// =========================================================================
// 1. EXPRESSION-BASED ALIAS RESOLUTION (MATCH GUARDS)
// =========================================================================
// * Professor's Note: This block uses Rust's powerful `match` statement combined with "Match Guards" (`if condition`).
//   Unlike a cascading `if/else if` chain, a `match` expression requires absolute exhaustiveness. 
//   The compiler will physically refuse to compile if we forget the catch-all `_ => None` arm at the bottom.
//   This architectural pattern guarantees that every possible import string is accounted for safely.
//   Learn more about Match Guards: https://doc.rust-lang.org/book/ch18-03-pattern-syntax.html#extra-conditionals-with-match-guards
//
// * Professor's Note: `PathBuf` is an owned, mutable path on the heap, similar to `String`. In contrast, 
//   `Path` is a borrowed slice of a path, similar to `str`. We return `Option<PathBuf>` because we are 
//   constructing new path strings dynamically (e.g., using `.join()`), which requires allocating owned heap memory.
//   Learn more about `PathBuf`: https://doc.rust-lang.org/std/path/struct.PathBuf.html
//   Learn more about `Option`: https://doc.rust-lang.org/std/option/enum.Option.html

/// Resolves a TypeScript import string to a physical file path.
///
/// This function simulates a subset of Node.js / TypeScript module resolution,
/// specifically hardcoding the `@zipfy/*` workspace aliases used in the monorepo
/// to avoid the overhead of parsing `tsconfig.json` during execution.
///
/// # Examples
///
/// ```
/// use std::path::Path;
/// use opencode_search::ast_explorer::resolver::resolve_import;
///
/// let root = Path::new("/mock/repo");
/// let resolved = resolve_import("/mock/repo/apps/api/src/main.ts", "@zipfy/db", root);
/// // Note: Returns None here if the target file doesn't actually exist on disk,
/// // because `resolve_extensions` checks the filesystem.
/// ```
pub fn resolve_import(source_path: &str, import_str: &str, repo_root: &Path) -> Option<PathBuf> {
    let resolved = match import_str {
        // * Highlight: Explicit Monorepo Packages
        s if s.starts_with("@zipfy/db") => Some(repo_root.join("packages/db/src/index.ts")),
        s if s.starts_with("@zipfy/core-shared") => Some(repo_root.join("packages/core-shared/src/index.ts")),
        s if s.starts_with("@zipfy/core-email") => Some(repo_root.join("packages/core-email/src/index.ts")),
        s if s.starts_with("@zipfy/core-users") => Some(repo_root.join("packages/core-users/src/index.ts")),
        s if s.starts_with("@zipfy/core-enrichment") => Some(repo_root.join("packages/core-enrichment/src/index.ts")),
        s if s.starts_with("@zipfy/core-pdf") => Some(repo_root.join("packages/core-pdf/src/index.ts")),
        s if s.starts_with("@zipfy/sdk") => Some(repo_root.join("packages/zipfy-sdk/src/index.ts")),
        
        // * Highlight: Absolute Monorepo Paths
        // ? Why iterate upwards?: In a monorepo, `@/` usually refers to the local `src/` folder of the 
        //   *current* workspace, not the absolute root of the entire git repository. We must walk up 
        //   the directory tree until we find the closest `package.json` to anchor the `@/` resolution.
        s if s.starts_with("@/") => {
            let mut curr = Path::new(source_path);
            let mut found = None;
            while let Some(parent) = curr.parent() {
                if parent.join("package.json").exists() {
                    let rest = s.trim_start_matches("@/");
                    found = Some(parent.join("src").join(rest));
                    break;
                }
                curr = parent;
            }
            found
        }
        
        // * Highlight: Relative Imports (e.g., `./utils` or `../types`)
        // ! Alert: We must safely strip the parent directory of the current file first. If the file has 
        //   no parent, we return `None` via the `?` propagation operator.
        //   Learn more about the `?` operator: https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html#a-shortcut-for-propagating-errors-the--operator
        s if s.starts_with('.') => {
            let parent = Path::new(source_path).parent()?;
            Some(parent.join(s))
        }
        _ => None,
    };

    if let Some(path) = resolved {
        resolve_extensions(path)
    } else {
        None
    }
}

// =========================================================================
// 2. FILE EXTENSION PROBING (EXPLICIT LOOKUPS)
// =========================================================================

/// Probes the filesystem to resolve a path without an extension to a valid TypeScript file.
///
/// It checks `.ts`, `.tsx`, `/index.ts`, and `/index.tsx` in that order.
///
/// # Examples
///
/// ```
/// use std::path::PathBuf;
/// use opencode_search::ast_explorer::resolver::resolve_extensions;
///
/// // If `file.ts` does not exist on disk, it returns None.
/// let resolved = resolve_extensions(PathBuf::from("/non_existent_file"));
/// assert_eq!(resolved, None);
/// ```
pub fn resolve_extensions(path: PathBuf) -> Option<PathBuf> {
    if path.is_file() {
        return Some(path);
    }
    
    // * Professor's Note: `.with_extension` is a high-level helper that replaces or adds the extension.
    //   `is_file` checks the physical disk to confirm the file exists.
    //   Learn more: https://doc.rust-lang.org/std/path/struct.PathBuf.html#method.with_extension
    let ext_ts = path.with_extension("ts");
    if ext_ts.is_file() { return Some(ext_ts); }
    let ext_tsx = path.with_extension("tsx");
    if ext_tsx.is_file() { return Some(ext_tsx); }
    
    // * Professor's Note: Handles directory index files (e.g., `import './utils'` where `./utils/index.ts` exists).
    let index_ts = path.join("index.ts");
    if index_ts.is_file() { return Some(index_ts); }
    let index_tsx = path.join("index.tsx");
    if index_tsx.is_file() { return Some(index_tsx); }

    None
}

// =========================================================================
// 3. CODEBASE EXCLUSION & IGNORE STRATEGY
// =========================================================================

/// Checks if a given path should be ignored during exploration.
///
/// Aggressively skips build directories, `node_modules`, and compiled targets
/// to keep the AST parser focused strictly on source code.
///
/// # Examples
///
/// ```
/// use std::path::Path;
/// use opencode_search::ast_explorer::resolver::is_ignored;
///
/// assert!(is_ignored(Path::new("/project/node_modules/library/index.js")));
/// assert!(is_ignored(Path::new("/project/dist/main.js")));
/// assert!(!is_ignored(Path::new("/project/src/main.ts")));
/// ```
pub fn is_ignored(path: &Path) -> bool {
    // * Professor's Note: `to_string_lossy` converts a OS path safely into a Rust UTF-8 String.
    //   If the path contains invalid UTF-8 bytes, it replaces them with `` instead of panicking.
    //   Learn more: https://doc.rust-lang.org/std/path/struct.Path.html#method.to_string_lossy
    let path_str = path.to_string_lossy();
    path_str.contains("/node_modules/") ||
    path_str.contains("/dist/") ||
    path_str.contains("/build/") ||
    path_str.contains("/.next/") ||
    path_str.contains("/target/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use std::fs::File;
    use std::io::Write;

    #[test]
    fn test_is_ignored() {
        assert!(is_ignored(Path::new("/some/path/node_modules/foo.ts")));
        assert!(is_ignored(Path::new("/some/path/dist/index.js")));
        assert!(!is_ignored(Path::new("/some/path/src/index.ts")));
    }

    #[test]
    fn test_resolve_import_alias() {
        let repo_root = Path::new("/mock/repo");
        let _resolved = resolve_import("/mock/repo/apps/api/src/main.ts", "@zipfy/db", repo_root);
        
        let dir = tempdir().unwrap();
        let repo_root = dir.path();
        
        let db_dir = repo_root.join("packages/db/src");
        std::fs::create_dir_all(&db_dir).unwrap();
        let db_index = db_dir.join("index.ts");
        let mut file = File::create(&db_index).unwrap();
        writeln!(file, "export const x = 1;").ok();

        let resolved = resolve_import(
            repo_root.join("apps/api/src/main.ts").to_str().unwrap(), 
            "@zipfy/db", 
            repo_root
        );
        
        assert_eq!(resolved.unwrap(), db_index);
    }
}
