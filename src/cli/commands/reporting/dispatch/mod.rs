pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for dispatch

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareDispatchConfigInput, PrepareDispatchConfigOutput,
    FormatDispatchOutputInput, FormatDispatchOutputResult,
};

/// Pure function to validate and prepare the input configuration for dispatch
pub fn prepare_dispatch_config(input: PrepareDispatchConfigInput) -> std::result::Result<PrepareDispatchConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareDispatchConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareDispatchConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for dispatch
pub fn format_dispatch_output(input: FormatDispatchOutputInput) -> FormatDispatchOutputResult {
    if input.success {
        FormatDispatchOutputResult {
            output_message: format!("Dispatch completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatDispatchOutputResult {
            output_message: format!("Dispatch failed to process items."),
        }
    }
}
