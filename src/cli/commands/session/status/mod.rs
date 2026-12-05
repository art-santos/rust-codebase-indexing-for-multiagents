pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for status

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareStatusConfigInput, PrepareStatusConfigOutput,
    FormatStatusOutputInput, FormatStatusOutputResult,
};

/// Pure function to validate and prepare the input configuration for status
pub fn prepare_status_config(input: PrepareStatusConfigInput) -> std::result::Result<PrepareStatusConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareStatusConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareStatusConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for status
pub fn format_status_output(input: FormatStatusOutputInput) -> FormatStatusOutputResult {
    if input.success {
        FormatStatusOutputResult {
            output_message: format!("Status completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatStatusOutputResult {
            output_message: format!("Status failed to process items."),
        }
    }
}
