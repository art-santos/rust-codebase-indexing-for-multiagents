pub mod types;

use crate::error::Result;
pub use types::SafeVirtualPath;

#[derive(Debug, Clone)]
pub struct Uninitialized;

#[derive(Debug, Clone)]
pub struct Draft {
    pub volatile_buffer: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct Committed {
    pub content: Vec<u8>,
    pub inode: u64,
    pub mtime: u64,
}

#[derive(Debug, Clone)]
pub struct Deleted;

// --- The Core Entity ---
#[derive(Debug)]
pub struct VirtualFile<S> {
    pub path: SafeVirtualPath,
    pub state: S,
}

impl VirtualFile<Uninitialized> {
    pub fn new(path: SafeVirtualPath) -> Self {
        Self { path, state: Uninitialized }
    }

    pub fn create(self) -> VirtualFile<Draft> {
        VirtualFile {
            path: self.path,
            state: Draft { volatile_buffer: Vec::new() },
        }
    }
}

impl VirtualFile<Draft> {
    pub fn write(mut self, data: &[u8]) -> Self {
        self.state.volatile_buffer.extend_from_slice(data);
        self
    }

    pub fn commit(self, inode: u64, mtime: u64) -> VirtualFile<Committed> {
        VirtualFile {
            path: self.path,
            state: Committed {
                content: self.state.volatile_buffer,
                inode,
                mtime,
            },
        }
    }
}

#[cfg(test)]
mod tests;
