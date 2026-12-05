pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for update_workspace

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareUpdateWorkspaceConfigInput, PrepareUpdateWorkspaceConfigOutput,
    FormatUpdateWorkspaceOutputInput, FormatUpdateWorkspaceOutputResult,
};

/// Pure function to validate and prepare the input configuration for update_workspace
pub fn prepare_update_workspace_config(input: PrepareUpdateWorkspaceConfigInput) -> std::result::Result<PrepareUpdateWorkspaceConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareUpdateWorkspaceConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareUpdateWorkspaceConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for update_workspace
pub fn format_update_workspace_output(input: FormatUpdateWorkspaceOutputInput) -> FormatUpdateWorkspaceOutputResult {
    if input.success {
        FormatUpdateWorkspaceOutputResult {
            output_message: format!("UpdateWorkspace completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatUpdateWorkspaceOutputResult {
            output_message: format!("UpdateWorkspace failed to process items."),
        }
    }
}
