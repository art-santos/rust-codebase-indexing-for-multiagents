use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TreeIngestArgs {
    pub root_path: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TreeIngestResult {
    pub files_added: usize,
    pub files_updated: usize,
    pub files_skipped: usize,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareTreeIngestConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareTreeIngestConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatTreeIngestOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatTreeIngestOutputResult {
    pub output_message: String,
}
