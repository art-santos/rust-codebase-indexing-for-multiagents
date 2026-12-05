use serde::{Deserialize, Serialize};
use crate::storage::traits::StorageStats;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct StatusArgs {}

#[derive(Debug, Serialize, Deserialize)]
pub struct StatusResponse {
    pub stats: StorageStats,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareStatusConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareStatusConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatStatusOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatStatusOutputResult {
    pub output_message: String,
}
