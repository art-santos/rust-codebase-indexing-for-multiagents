use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolsClearResult {
    pub success: bool,
    pub records_deleted: usize,
}
