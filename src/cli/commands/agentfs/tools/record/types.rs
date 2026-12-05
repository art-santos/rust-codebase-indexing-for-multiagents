use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolsRecordArgs {
    pub name: String,
    pub input: String,
    pub output: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolsRecordResult {
    pub success: bool,
    pub id: String,
}
