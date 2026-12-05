use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct KvClearResult {
    pub success: bool,
    pub keys_deleted: usize,
}
