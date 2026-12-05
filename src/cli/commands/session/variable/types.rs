use serde::{Deserialize, Serialize};
use crate::core::ContextValue;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VariableArgs {
    pub name: String,
    pub value: Option<String>,
    pub delete: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VariableResponse {
    pub key: String,
    pub value: Option<ContextValue>,
    pub action: String,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareVariableConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareVariableConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatVariableOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatVariableOutputResult {
    pub output_message: String,
}
