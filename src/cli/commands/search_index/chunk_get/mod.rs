pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for chunk_get

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareChunkGetConfigInput, PrepareChunkGetConfigOutput,
    FormatChunkGetOutputInput, FormatChunkGetOutputResult,
};

/// Pure function to validate and prepare the input configuration for chunk_get
pub fn prepare_chunk_get_config(input: PrepareChunkGetConfigInput) -> std::result::Result<PrepareChunkGetConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareChunkGetConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareChunkGetConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for chunk_get
pub fn format_chunk_get_output(input: FormatChunkGetOutputInput) -> FormatChunkGetOutputResult {
    if input.success {
        FormatChunkGetOutputResult {
            output_message: format!("ChunkGet completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatChunkGetOutputResult {
            output_message: format!("ChunkGet failed to process items."),
        }
    }
}
