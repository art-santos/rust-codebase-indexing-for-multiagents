pub mod types;
pub use types::LinkRelation;

#[derive(Debug, Clone)]
pub struct ObsidianEdge {
    pub source_ino: u64,
    pub target_ino: u64,
    pub relation_type: LinkRelation,
}

impl ObsidianEdge {
    pub fn new(source_ino: u64, target_ino: u64, relation_type: LinkRelation) -> Result<Self, String> {
        if source_ino == target_ino {
            return Err("Self-referencing edges are not allowed".to_string());
        }
        Ok(Self { source_ino, target_ino, relation_type })
    }

    pub fn to_backlink(&self) -> Self {
        Self {
            source_ino: self.target_ino,
            target_ino: self.source_ino,
            relation_type: LinkRelation::Backlink,
        }
    }
}

#[cfg(test)]
mod tests;
