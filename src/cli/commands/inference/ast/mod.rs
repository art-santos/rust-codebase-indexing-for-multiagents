pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for ast

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareAstConfigInput, PrepareAstConfigOutput,
    FormatAstOutputInput, FormatAstOutputResult,
};

/// Pure function to validate and prepare the input configuration for ast
pub fn prepare_ast_config(input: PrepareAstConfigInput) -> std::result::Result<PrepareAstConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareAstConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareAstConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for ast
pub fn format_ast_output(input: FormatAstOutputInput) -> FormatAstOutputResult {
    if input.success {
        FormatAstOutputResult {
            output_message: format!("Ast completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatAstOutputResult {
            output_message: format!("Ast failed to process items."),
        }
    }
}
