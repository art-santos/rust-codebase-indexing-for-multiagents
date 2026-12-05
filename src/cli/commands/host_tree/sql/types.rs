use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SqlQueryResponse {
    pub rows: Vec<serde_json::Value>,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareSqlConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareSqlConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatSqlOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatSqlOutputResult {
    pub output_message: String,
}
