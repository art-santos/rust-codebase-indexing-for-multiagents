pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for chunk_embed

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareChunkEmbedConfigInput, PrepareChunkEmbedConfigOutput,
    FormatChunkEmbedOutputInput, FormatChunkEmbedOutputResult,
};

/// Pure function to validate and prepare the input configuration for chunk_embed
pub fn prepare_chunk_embed_config(input: PrepareChunkEmbedConfigInput) -> std::result::Result<PrepareChunkEmbedConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareChunkEmbedConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareChunkEmbedConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for chunk_embed
pub fn format_chunk_embed_output(input: FormatChunkEmbedOutputInput) -> FormatChunkEmbedOutputResult {
    if input.success {
        FormatChunkEmbedOutputResult {
            output_message: format!("ChunkEmbed completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatChunkEmbedOutputResult {
            output_message: format!("ChunkEmbed failed to process items."),
        }
    }
}
