pub mod types;

use crate::error::Result;
pub use types::SafePhysicalPath;

pub struct NonExistent;
pub struct Synced {
    pub host_hash: String,
}
pub struct ModifiedLocally {
    pub original_host_hash: String,
    pub drifted_host_hash: String,
}
pub struct Orphaned {
    pub last_known_hash: String,
}

pub struct PhysicalFile<S> {
    pub path: SafePhysicalPath,
    pub state: S,
}

impl PhysicalFile<NonExistent> {
    pub fn new(path: SafePhysicalPath) -> Self {
        Self { path, state: NonExistent }
    }

    pub fn write_from_sandbox(self, hash: String) -> PhysicalFile<Synced> {
        PhysicalFile { path: self.path, state: Synced { host_hash: hash } }
    }
}

impl PhysicalFile<Synced> {
    pub fn detect_human_edit(self, drifted_hash: String) -> PhysicalFile<ModifiedLocally> {
        PhysicalFile {
            path: self.path,
            state: ModifiedLocally { original_host_hash: self.state.host_hash, drifted_host_hash: drifted_hash },
        }
    }
    
    pub fn sandbox_deletion_detected(self) -> PhysicalFile<Orphaned> {
        PhysicalFile { path: self.path, state: Orphaned { last_known_hash: self.state.host_hash } }
    }
}

impl PhysicalFile<Orphaned> {
    pub fn execute_deletion(self) -> PhysicalFile<NonExistent> {
        PhysicalFile { path: self.path, state: NonExistent }
    }
}

#[cfg(test)]
mod tests;
