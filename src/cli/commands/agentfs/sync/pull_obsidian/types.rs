use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SyncPullObsidianResult {
    pub success: bool,
    pub files_synced: usize,
}
