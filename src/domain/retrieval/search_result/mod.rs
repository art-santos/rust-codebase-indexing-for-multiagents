pub mod types;

#[derive(Debug, Clone)]
pub struct SearchResult {
    pub chunk_id: u64,
    pub score: f64,
    pub file_path: String,
    pub preview_content: String,
}

impl SearchResult {
    pub fn new(chunk_id: u64, score: f64, file_path: String, preview_content: String) -> Result<Self, String> {
        if !(0.0..=1.0).contains(&score) {
            return Err("Score must be between 0.0 and 1.0".to_string());
        }
        Ok(Self { chunk_id, score, file_path, preview_content })
    }
}

#[cfg(test)]
mod tests;
