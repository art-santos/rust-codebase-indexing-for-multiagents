use serde::{Deserialize, Serialize};
use crate::core::Context;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ExploreArgs {
    pub files: Vec<String>,
    pub depth: usize,
    pub raw: bool,
    pub dependencies_only: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExploreResponse {
    pub files: Vec<String>,
    pub depth: usize,
    pub context: Context,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RawCode { pub path: std::path::PathBuf, pub content: String }
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SignatureGraph { pub path: std::path::PathBuf, pub exports: Vec<String>, pub imports: Vec<String> }
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ExpandedGraph { pub files: Vec<SignatureGraph>, pub resolved_depth: usize }
// Pipeline: ExploreArgs -> Vec<RawCode> -> Vec<ParsedAST> -> ExpandedGraph -> ExploreResponse


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareExploreConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareExploreConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatExploreOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatExploreOutputResult {
    pub output_message: String,
}
