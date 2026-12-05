pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for tree_ingest

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareTreeIngestConfigInput, PrepareTreeIngestConfigOutput,
    FormatTreeIngestOutputInput, FormatTreeIngestOutputResult,
};

/// Pure function to validate and prepare the input configuration for tree_ingest
pub fn prepare_tree_ingest_config(input: PrepareTreeIngestConfigInput) -> std::result::Result<PrepareTreeIngestConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareTreeIngestConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareTreeIngestConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for tree_ingest
pub fn format_tree_ingest_output(input: FormatTreeIngestOutputInput) -> FormatTreeIngestOutputResult {
    if input.success {
        FormatTreeIngestOutputResult {
            output_message: format!("TreeIngest completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatTreeIngestOutputResult {
            output_message: format!("TreeIngest failed to process items."),
        }
    }
}
