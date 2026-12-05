pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for sql

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareSqlConfigInput, PrepareSqlConfigOutput,
    FormatSqlOutputInput, FormatSqlOutputResult,
};

/// Pure function to validate and prepare the input configuration for sql
pub fn prepare_sql_config(input: PrepareSqlConfigInput) -> std::result::Result<PrepareSqlConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareSqlConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareSqlConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for sql
pub fn format_sql_output(input: FormatSqlOutputInput) -> FormatSqlOutputResult {
    if input.success {
        FormatSqlOutputResult {
            output_message: format!("Sql completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatSqlOutputResult {
            output_message: format!("Sql failed to process items."),
        }
    }
}
