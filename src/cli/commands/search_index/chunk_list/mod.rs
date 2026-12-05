pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for chunk_list

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareChunkListConfigInput, PrepareChunkListConfigOutput,
    FormatChunkListOutputInput, FormatChunkListOutputResult,
};

/// Pure function to validate and prepare the input configuration for chunk_list
pub fn prepare_chunk_list_config(input: PrepareChunkListConfigInput) -> std::result::Result<PrepareChunkListConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareChunkListConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareChunkListConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for chunk_list
pub fn format_chunk_list_output(input: FormatChunkListOutputInput) -> FormatChunkListOutputResult {
    if input.success {
        FormatChunkListOutputResult {
            output_message: format!("ChunkList completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatChunkListOutputResult {
            output_message: format!("ChunkList failed to process items."),
        }
    }
}
