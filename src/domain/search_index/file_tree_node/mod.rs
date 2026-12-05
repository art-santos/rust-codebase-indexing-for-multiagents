pub mod types;

use crate::error::Result;
pub use types::FileExtension;
use crate::domain::host::physical_file::SafePhysicalPath;

pub struct Unmapped;
pub struct Mapped {
    pub file_extension: FileExtension,
    pub size_bytes: u64,
}
pub struct Pruned;

pub struct FileTreeNode<S> {
    pub path: SafePhysicalPath,
    pub state: S,
}

impl FileTreeNode<Unmapped> {
    pub fn new(path: SafePhysicalPath) -> Self {
        Self { path, state: Unmapped }
    }

    pub fn discover(self, file_extension: FileExtension, size_bytes: u64) -> FileTreeNode<Mapped> {
        FileTreeNode {
            path: self.path,
            state: Mapped { file_extension, size_bytes },
        }
    }
}

impl FileTreeNode<Mapped> {
    pub fn handle_file_deletion(self) -> FileTreeNode<Pruned> {
        FileTreeNode { path: self.path, state: Pruned }
    }
}

#[cfg(test)]
mod tests;
