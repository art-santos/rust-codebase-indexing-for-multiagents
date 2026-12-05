pub mod types;

pub use types::{SafeVirtualPath, Frontmatter};

#[derive(Debug, Clone)]
pub struct Unindexed {
    pub raw_content: String,
}

#[derive(Debug, Clone)]
pub struct Indexed {
    pub raw_content: String,
    pub frontmatter: Frontmatter,
    pub tags: Vec<String>,
    pub mtime: u64,
}

#[derive(Debug, Clone)]
pub struct Stale {
    pub last_mtime: u64,
}

#[derive(Debug)]
pub struct ObsidianNode<S> {
    pub path: SafeVirtualPath,
    pub state: S,
}

impl ObsidianNode<Unindexed> {
    pub fn new(path: SafeVirtualPath, raw_content: String) -> Self {
        Self { path, state: Unindexed { raw_content } }
    }

    pub fn index(self, frontmatter: Frontmatter, tags: Vec<String>, mtime: u64) -> ObsidianNode<Indexed> {
        ObsidianNode {
            path: self.path,
            state: Indexed {
                raw_content: self.state.raw_content,
                frontmatter,
                tags,
                mtime,
            },
        }
    }
}

impl ObsidianNode<Indexed> {
    pub fn mark_stale(self) -> ObsidianNode<Stale> {
        ObsidianNode {
            path: self.path,
            state: Stale { last_mtime: self.state.mtime },
        }
    }
}

#[cfg(test)]
mod tests;
