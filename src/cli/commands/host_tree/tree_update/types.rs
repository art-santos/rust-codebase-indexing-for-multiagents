use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TreeUpdateArgs {
    pub paths: Vec<String>,
    pub ignore: String,
    pub extensions: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TreeUpdateResult {
    pub paths_processed: usize,
    pub rows_upserted: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FileMetadata { pub path: String, pub size: usize, pub modified: u64 }
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FileHash { pub path: String, pub hash: String }
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChangedFiles { pub added: Vec<String>, pub modified: Vec<String>, pub deleted: Vec<String> }
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct IndexableData { pub path: String, pub metadata_json: String, pub text_content: Option<String> }
// Pipeline: TreeUpdateArgs -> Vec<FileHash> -> ChangedFiles -> Vec<IndexableData> -> TreeUpdateResult


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareTreeUpdateConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareTreeUpdateConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatTreeUpdateOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatTreeUpdateOutputResult {
    pub output_message: String,
}
