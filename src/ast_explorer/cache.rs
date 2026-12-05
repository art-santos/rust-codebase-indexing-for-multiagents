use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CacheEntry {
    pub signature_hash: u64,
    pub signature: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Cache {
    pub entries: HashMap<String, CacheEntry>,
}

// =========================================================================
// 1. PERSISTENT CACHE MANAGER
// =========================================================================

impl Cache {
    pub fn load(repo_root: &Path) -> Self {
        let cache_path = Self::get_cache_path(repo_root);
        if cache_path.exists() {
            if let Ok(content) = fs::read_to_string(&cache_path) {
                if let Ok(cache) = serde_json::from_str(&content) {
                    return cache;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self, repo_root: &Path) -> anyhow::Result<()> {
        let cache_path = Self::get_cache_path(repo_root);
        if let Some(parent) = cache_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let serialized = serde_json::to_string_pretty(self)?;
        fs::write(cache_path, serialized)?;
        Ok(())
    }

    pub fn get_cache_path(repo_root: &Path) -> PathBuf {
        repo_root.join(".opencode").join("context_cache.json")
    }

    pub fn calculate_hash(text: &str) -> u64 {
        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        hasher.finish()
    }
}
