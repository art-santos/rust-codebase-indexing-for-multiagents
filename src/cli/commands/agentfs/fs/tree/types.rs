use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct TreeArgs {
    pub root_path: String,
    pub max_depth: usize,
}

// TreeResult uses the general TreeNode we defined earlier, or similar.
#[derive(Debug, Serialize, Deserialize)]
pub struct FsTreeNode {
    pub name: String,
    pub is_dir: bool,
    pub children: Option<Vec<FsTreeNode>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TreeResult {
    pub tree: FsTreeNode,
}
