use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct KvDeleteArgs {
    pub key: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct KvDeleteResult {
    pub success: bool,
    pub key: String,
}
