use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SyncPullCodebaseResult {
    pub success: bool,
    pub files_synced: usize,
}
