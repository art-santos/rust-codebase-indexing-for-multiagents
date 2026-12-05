use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TreeIndexAllArgs {
    pub ignore: String,
    pub extensions: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TreeIndexResult {
    pub directories_scanned: usize,
    pub files_indexed: usize,
}


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareTreeIndexAllConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareTreeIndexAllConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatTreeIndexAllOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatTreeIndexAllOutputResult {
    pub output_message: String,
}
