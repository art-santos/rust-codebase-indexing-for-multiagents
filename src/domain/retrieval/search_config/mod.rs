pub mod types;

#[derive(Debug, Clone)]
pub struct SearchConfig {
    pub top_k: u32,
    pub threshold: f32,
    pub semantic_enabled: bool,
    pub bm25_enabled: bool,
}

impl Default for SearchConfig {
    fn default() -> Self {
        Self { top_k: 10, threshold: 0.0, semantic_enabled: true, bm25_enabled: true }
    }
}

#[cfg(test)]
mod tests;
