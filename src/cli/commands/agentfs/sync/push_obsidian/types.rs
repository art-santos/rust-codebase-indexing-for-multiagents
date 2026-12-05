use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SyncPushObsidianResult {
    pub success: bool,
    pub files_synced: usize,
}
