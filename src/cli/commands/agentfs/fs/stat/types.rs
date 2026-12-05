use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct StatArgs {
    pub path: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StatResult {
    pub size: usize,
    pub is_dir: bool,
    pub created_at: u64,
    pub modified_at: u64,
}
