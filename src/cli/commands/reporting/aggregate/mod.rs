pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for aggregate

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareAggregateConfigInput, PrepareAggregateConfigOutput,
    FormatAggregateOutputInput, FormatAggregateOutputResult,
};

/// Pure function to validate and prepare the input configuration for aggregate
pub fn prepare_aggregate_config(input: PrepareAggregateConfigInput) -> std::result::Result<PrepareAggregateConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareAggregateConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareAggregateConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for aggregate
pub fn format_aggregate_output(input: FormatAggregateOutputInput) -> FormatAggregateOutputResult {
    if input.success {
        FormatAggregateOutputResult {
            output_message: format!("Aggregate completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatAggregateOutputResult {
            output_message: format!("Aggregate failed to process items."),
        }
    }
}
