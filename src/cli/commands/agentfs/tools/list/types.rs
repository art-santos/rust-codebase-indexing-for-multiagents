use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolsListArgs {
    pub name: Option<String>,
    pub limit: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolRecordSummary {
    pub id: String,
    pub name: String,
    pub started_at: u64,
    pub ended_at: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolsListResult {
    pub records: Vec<ToolRecordSummary>,
}
