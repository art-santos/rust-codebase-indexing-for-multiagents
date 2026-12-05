use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct AppendArgs {
    pub virtual_path: String,
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AppendResult {
    pub success: bool,
    pub bytes_appended: usize,
}
