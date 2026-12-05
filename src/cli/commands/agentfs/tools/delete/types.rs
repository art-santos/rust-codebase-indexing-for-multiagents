use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolsDeleteArgs {
    pub id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolsDeleteResult {
    pub success: bool,
    pub id: String,
}
