use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolsGetArgs {
    pub id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolRecord {
    pub id: String,
    pub name: String,
    pub started_at: u64,
    pub ended_at: u64,
    pub input: serde_json::Value,
    pub output: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolsGetResult {
    pub record: Option<ToolRecord>,
}
