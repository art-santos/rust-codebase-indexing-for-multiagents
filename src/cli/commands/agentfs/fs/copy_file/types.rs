use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct CopyArgs {
    pub src_path: String,
    pub dest_path: String,
    pub overwrite: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CopyResult {
    pub success: bool,
    pub bytes_copied: usize,
}
