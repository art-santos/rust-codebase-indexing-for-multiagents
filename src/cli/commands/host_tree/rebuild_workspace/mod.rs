pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for rebuild_workspace

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareRebuildWorkspaceConfigInput, PrepareRebuildWorkspaceConfigOutput,
    FormatRebuildWorkspaceOutputInput, FormatRebuildWorkspaceOutputResult,
};

/// Pure function to validate and prepare the input configuration for rebuild_workspace
pub fn prepare_rebuild_workspace_config(input: PrepareRebuildWorkspaceConfigInput) -> std::result::Result<PrepareRebuildWorkspaceConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareRebuildWorkspaceConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareRebuildWorkspaceConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for rebuild_workspace
pub fn format_rebuild_workspace_output(input: FormatRebuildWorkspaceOutputInput) -> FormatRebuildWorkspaceOutputResult {
    if input.success {
        FormatRebuildWorkspaceOutputResult {
            output_message: format!("RebuildWorkspace completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatRebuildWorkspaceOutputResult {
            output_message: format!("RebuildWorkspace failed to process items."),
        }
    }
}
