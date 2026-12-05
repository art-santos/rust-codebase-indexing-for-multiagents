use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ExistsArgs {
    pub path: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExistsResult {
    pub exists: bool,
    pub is_directory: bool,
}
