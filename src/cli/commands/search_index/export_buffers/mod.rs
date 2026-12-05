pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for export_buffers

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareExportBuffersConfigInput, PrepareExportBuffersConfigOutput,
    FormatExportBuffersOutputInput, FormatExportBuffersOutputResult,
};

/// Pure function to validate and prepare the input configuration for export_buffers
pub fn prepare_export_buffers_config(input: PrepareExportBuffersConfigInput) -> std::result::Result<PrepareExportBuffersConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareExportBuffersConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareExportBuffersConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for export_buffers
pub fn format_export_buffers_output(input: FormatExportBuffersOutputInput) -> FormatExportBuffersOutputResult {
    if input.success {
        FormatExportBuffersOutputResult {
            output_message: format!("ExportBuffers completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatExportBuffersOutputResult {
            output_message: format!("ExportBuffers failed to process items."),
        }
    }
}
