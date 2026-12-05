pub mod types;

use crate::error::Result;
pub use types::ValidFileSize;
use crate::domain::host::physical_file::SafePhysicalPath;

pub struct Unindexed {
    pub raw_content: String,
}
pub struct Indexed {
    pub raw_content: String,
    pub ast_dependencies: Vec<String>,
    pub ast_roles: Vec<String>,
}
pub struct Outdated {
    pub stale_dependencies: Vec<String>,
}

pub struct Buffer<S> {
    pub source_path: SafePhysicalPath,
    pub state: S,
}

impl Buffer<Unindexed> {
    pub fn new(source_path: SafePhysicalPath, raw_content: String) -> Self {
        Self { source_path, state: Unindexed { raw_content } }
    }

    pub fn parse_ast(self, dependencies: Vec<String>, roles: Vec<String>) -> Buffer<Indexed> {
        Buffer {
            source_path: self.source_path,
            state: Indexed { raw_content: self.state.raw_content, ast_dependencies: dependencies, ast_roles: roles },
        }
    }
}

impl Buffer<Indexed> {
    pub fn detect_file_change(self) -> Buffer<Outdated> {
        Buffer {
            source_path: self.source_path,
            state: Outdated { stale_dependencies: self.state.ast_dependencies },
        }
    }
}

#[cfg(test)]
mod tests;
