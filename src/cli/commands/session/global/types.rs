use serde::{Deserialize, Serialize};
use crate::core::ContextValue;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GlobalArgs {
    pub name: String,
    pub value: Option<String>,
    pub delete: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GlobalResponse {
    pub key: String,
    pub value: Option<ContextValue>,
    pub action: String,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareGlobalConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareGlobalConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatGlobalOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatGlobalOutputResult {
    pub output_message: String,
}
