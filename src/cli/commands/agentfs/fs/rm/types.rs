use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct RmArgs {
    pub path: String,
    pub recursive: bool,
    pub force: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RmResult {
    pub success: bool,
}
