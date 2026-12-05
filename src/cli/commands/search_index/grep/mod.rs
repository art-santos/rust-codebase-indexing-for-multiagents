pub mod types;
#[cfg(test)]
pub mod tests;

use std::path::Path;
use regex::RegexBuilder;
use crate::error::{CommandError, Result, OpencodeConfigError};
use crate::storage::{SqliteStorage, Storage};
use crate::cli::commands::resolve_buffer;
use crate::cli::output::{OutputFormat, format_grep_matches, GrepMatch};

use self::types::{
    PrepareGrepConfigInput, PrepareGrepConfigOutput,
    FormatGrepOutputInput, FormatGrepOutputResult,
};

/// Pure function to validate and prepare the input configuration for grep
pub fn prepare_grep_config(input: PrepareGrepConfigInput) -> std::result::Result<PrepareGrepConfigOutput, OpencodeConfigError> {
    if input.identifier.trim().is_empty() {
        return Err(OpencodeConfigError::EmptyWhitespace);
    }
    if input.pattern.trim().is_empty() {
        return Err(OpencodeConfigError::EmptyWhitespace);
    }
    Ok(PrepareGrepConfigOutput {
        identifier: input.identifier.trim().to_string(),
        pattern: input.pattern,
        max_matches: input.max_matches,
        window: input.window,
        ignore_case: input.ignore_case,
    })
}

/// Pure function to format the output data for grep
pub fn format_grep_output(input: FormatGrepOutputInput) -> FormatGrepOutputResult {
    FormatGrepOutputResult {
        output_message: format_grep_matches(&input.matches, &input.pattern, input.format),
    }
}

/// Relocated async execution handler for grep
pub async fn cmd_grep(
    db_path: &Path,
    config: PrepareGrepConfigOutput,
    format: OutputFormat,
) -> Result<String> {
    let storage = SqliteStorage::open(db_path).await?;
    let buffer = resolve_buffer(&storage, &config.identifier).await?;

    let regex = RegexBuilder::new(&config.pattern)
        .case_insensitive(config.ignore_case)
        .build()
        .map_err(|e| CommandError::InvalidArgument(format!("Invalid regex: {e}")))?;

    let mut matches = Vec::new();
    for m in regex.find_iter(&buffer.content) {
        if matches.len() >= config.max_matches {
            break;
        }

        let start = m.start().saturating_sub(config.window);
        let end = (m.end() + config.window).min(buffer.content.len());

        // Find valid UTF-8 boundaries
        let start = crate::io::find_char_boundary(&buffer.content, start);
        let end = crate::io::find_char_boundary(&buffer.content, end);

        matches.push(GrepMatch {
            offset: m.start(),
            matched: m.as_str().to_string(),
            snippet: buffer.content[start..end].to_string(),
        });
    }

    let output_input = FormatGrepOutputInput {
        matches,
        pattern: config.pattern,
        format,
    };
    Ok(format_grep_output(output_input).output_message)
}
