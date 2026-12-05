use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TreeMergeArgs {
    pub session: String,
    pub commit: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TreeMergeResult {
    pub success: bool,
    pub commit_hash: String,
    pub rows_merged: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SessionDbState { pub rows: Vec<serde_json::Value> }
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DbDiff { pub insert: Vec<serde_json::Value>, pub delete_ids: Vec<i64> }
// Pipeline: TreeMergeArgs -> SessionDbState -> DbDiff -> TreeMergeResult


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareTreeMergeConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareTreeMergeConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatTreeMergeOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatTreeMergeOutputResult {
    pub output_message: String,
}
