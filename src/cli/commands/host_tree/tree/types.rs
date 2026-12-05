use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TreeArgs {
    pub root_path: String,
    pub max_depth: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FsTreeNode {
    pub name: String,
    pub is_dir: bool,
    pub children: Option<Vec<FsTreeNode>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TreeResponse {
    pub root: String,
    pub tree: FsTreeNode,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareTreeConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareTreeConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatTreeOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatTreeOutputResult {
    pub output_message: String,
}
