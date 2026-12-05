pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for variable

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareVariableConfigInput, PrepareVariableConfigOutput,
    FormatVariableOutputInput, FormatVariableOutputResult,
};

/// Pure function to validate and prepare the input configuration for variable
pub fn prepare_variable_config(input: PrepareVariableConfigInput) -> std::result::Result<PrepareVariableConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareVariableConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareVariableConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for variable
pub fn format_variable_output(input: FormatVariableOutputInput) -> FormatVariableOutputResult {
    if input.success {
        FormatVariableOutputResult {
            output_message: format!("Variable completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatVariableOutputResult {
            output_message: format!("Variable failed to process items."),
        }
    }
}
