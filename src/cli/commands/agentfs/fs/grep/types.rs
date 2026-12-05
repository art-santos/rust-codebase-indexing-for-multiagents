use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct GrepArgs {
    pub pattern: String,
    pub scope_path: Option<String>,
    pub regex: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GrepResult {
    pub matches: Vec<crate::cli::output::GrepMatch>,
}
