pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for init

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareInitConfigInput, PrepareInitConfigOutput,
    FormatInitOutputInput, FormatInitOutputResult,
};

/// Pure function to validate and prepare the input configuration for init
pub fn prepare_init_config(input: PrepareInitConfigInput) -> std::result::Result<PrepareInitConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareInitConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareInitConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for init
pub fn format_init_output(input: FormatInitOutputInput) -> FormatInitOutputResult {
    if input.success {
        FormatInitOutputResult {
            output_message: format!("Init completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatInitOutputResult {
            output_message: format!("Init failed to process items."),
        }
    }
}
