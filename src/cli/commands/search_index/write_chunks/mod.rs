pub mod types;
#[cfg(test)]
pub mod tests;

use std::path::{Path, PathBuf};
use crate::error::{Result, OpencodeConfigError, StorageError};
use crate::chunking::{ChunkerMetadata, create_chunker};
use crate::storage::{Storage, SqliteStorage};
use crate::cli::commands::{open_storage, resolve_buffer};
use crate::cli::output::{OutputFormat, format_write_chunks_result};

use self::types::{
    PrepareWriteChunksConfigInput, PrepareWriteChunksConfigOutput,
    FormatWriteChunksOutputInput, FormatWriteChunksOutputResult,
};

/// Pure function to validate and prepare the input configuration for write_chunks
pub fn prepare_write_chunks_config(input: PrepareWriteChunksConfigInput) -> std::result::Result<PrepareWriteChunksConfigOutput, OpencodeConfigError> {
    if input.identifier.trim().is_empty() {
        return Err(OpencodeConfigError::EmptyWhitespace);
    }
    if input.chunk_size == 0 || input.overlap >= input.chunk_size {
        return Err(OpencodeConfigError::EmptyWhitespace);
    }
    Ok(PrepareWriteChunksConfigOutput {
        identifier: input.identifier.trim().to_string(),
        out_dir: input.out_dir,
        chunk_size: input.chunk_size,
        overlap: input.overlap,
        prefix: input.prefix,
    })
}

/// Pure function to format the output data for write_chunks
pub fn format_write_chunks_output(input: FormatWriteChunksOutputInput) -> FormatWriteChunksOutputResult {
    FormatWriteChunksOutputResult {
        output_message: format_write_chunks_result(&input.paths, input.format),
    }
}

/// Relocated async execution handler for write_chunks
pub async fn cmd_write_chunks(
    db_path: &Path,
    config: PrepareWriteChunksConfigOutput,
    format: OutputFormat,
) -> Result<String> {
    let mut storage = open_storage(db_path).await?;
    let buffer = resolve_buffer(&storage, &config.identifier).await?;
    let buffer_id = buffer.id.unwrap_or(0);

    // Create chunker and chunk the content
    let chunker = create_chunker("semantic")?;
    let meta = ChunkerMetadata::with_size_and_overlap(config.chunk_size, config.overlap);
    let chunks = chunker.chunk(buffer_id, &buffer.content, Some(&meta))?;

    // Store chunks in SQLite
    storage.add_chunks(buffer_id, &chunks).await?;

    // Update buffer with chunk count
    let mut updated_buffer =
        storage
            .get_buffer(buffer_id).await?
            .ok_or_else(|| StorageError::BufferNotFound {
                identifier: buffer_id.to_string(),
            })?;
    updated_buffer.set_chunk_count(chunks.len());
    storage.update_buffer(&updated_buffer).await?;

    // Write chunks to files
    let chunks_iter = chunks
        .iter()
        .enumerate()
        .map(|(i, c)| (i, c.content.as_str()));
    let paths = crate::io::reader::write_chunks(&config.out_dir, chunks_iter, &config.prefix)?;

    let output_input = FormatWriteChunksOutputInput {
        paths,
        format,
    };
    Ok(format_write_chunks_output(output_input).output_message)
}
