use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AstArgs {
    // Currently no explicit clap struct for standalone ast in parser
    pub query: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AstNodeLocation {
    pub start_byte: usize,
    pub end_byte: usize,
    pub start_line: usize,
    pub end_line: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AstSignature {
    pub node_type: String,
    pub identifier: String,
    pub location: AstNodeLocation,
    pub snippet: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AstCommandResponse {
    pub file_path: String,
    pub signatures: Vec<AstSignature>,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareAstConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareAstConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatAstOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatAstOutputResult {
    pub output_message: String,
}
