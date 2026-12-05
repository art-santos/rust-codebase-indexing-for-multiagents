use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct KvGetArgs {
    pub key: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct KvGetResult {
    pub key: String,
    pub value: Option<String>,
}
