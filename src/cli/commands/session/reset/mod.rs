pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for reset

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareResetConfigInput, PrepareResetConfigOutput,
    FormatResetOutputInput, FormatResetOutputResult,
};

/// Pure function to validate and prepare the input configuration for reset
pub fn prepare_reset_config(input: PrepareResetConfigInput) -> std::result::Result<PrepareResetConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareResetConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareResetConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for reset
pub fn format_reset_output(input: FormatResetOutputInput) -> FormatResetOutputResult {
    if input.success {
        FormatResetOutputResult {
            output_message: format!("Reset completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatResetOutputResult {
            output_message: format!("Reset failed to process items."),
        }
    }
}
