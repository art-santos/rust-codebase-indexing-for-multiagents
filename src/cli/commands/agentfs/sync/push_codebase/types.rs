use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SyncPushCodebaseResult {
    pub success: bool,
    pub files_synced: usize,
}
