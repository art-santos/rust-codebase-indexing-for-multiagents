pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for chunk_status

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareChunkStatusConfigInput, PrepareChunkStatusConfigOutput,
    FormatChunkStatusOutputInput, FormatChunkStatusOutputResult,
};

/// Pure function to validate and prepare the input configuration for chunk_status
pub fn prepare_chunk_status_config(input: PrepareChunkStatusConfigInput) -> std::result::Result<PrepareChunkStatusConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareChunkStatusConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareChunkStatusConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for chunk_status
pub fn format_chunk_status_output(input: FormatChunkStatusOutputInput) -> FormatChunkStatusOutputResult {
    if input.success {
        FormatChunkStatusOutputResult {
            output_message: format!("ChunkStatus completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatChunkStatusOutputResult {
            output_message: format!("ChunkStatus failed to process items."),
        }
    }
}
