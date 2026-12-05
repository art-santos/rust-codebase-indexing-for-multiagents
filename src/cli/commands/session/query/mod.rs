pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for query

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareQueryConfigInput, PrepareQueryConfigOutput,
    FormatQueryOutputInput, FormatQueryOutputResult,
};

/// Pure function to validate and prepare the input configuration for query
pub fn prepare_query_config(input: PrepareQueryConfigInput) -> std::result::Result<PrepareQueryConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareQueryConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareQueryConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for query
pub fn format_query_output(input: FormatQueryOutputInput) -> FormatQueryOutputResult {
    if input.success {
        FormatQueryOutputResult {
            output_message: format!("Query completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatQueryOutputResult {
            output_message: format!("Query failed to process items."),
        }
    }
}
