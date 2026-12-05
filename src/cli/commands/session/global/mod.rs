pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for global

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareGlobalConfigInput, PrepareGlobalConfigOutput,
    FormatGlobalOutputInput, FormatGlobalOutputResult,
};

/// Pure function to validate and prepare the input configuration for global
pub fn prepare_global_config(input: PrepareGlobalConfigInput) -> std::result::Result<PrepareGlobalConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareGlobalConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareGlobalConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for global
pub fn format_global_output(input: FormatGlobalOutputInput) -> FormatGlobalOutputResult {
    if input.success {
        FormatGlobalOutputResult {
            output_message: format!("Global completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatGlobalOutputResult {
            output_message: format!("Global failed to process items."),
        }
    }
}
