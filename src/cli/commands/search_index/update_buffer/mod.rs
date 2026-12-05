pub mod types;
#[cfg(test)]
pub mod tests;

use std::path::Path;
use std::io::{self, Read};
use crate::error::{CommandError, Result, OpencodeConfigError};
use crate::core::Buffer;
use crate::chunking::{ChunkerMetadata, create_chunker};
use crate::storage::{SqliteStorage, Storage};
use crate::cli::commands::{open_storage, resolve_buffer};
use crate::cli::output::OutputFormat;

use self::types::{
    PrepareUpdateBufferConfigInput, PrepareUpdateBufferConfigOutput,
    FormatUpdateBufferOutputInput, FormatUpdateBufferOutputResult,
};

/// Pure function to validate and prepare the input configuration for update_buffer
pub fn prepare_update_buffer_config(input: PrepareUpdateBufferConfigInput) -> std::result::Result<PrepareUpdateBufferConfigOutput, OpencodeConfigError> {
    if input.identifier.trim().is_empty() {
        return Err(OpencodeConfigError::EmptyWhitespace);
    }
    if input.overlap >= input.chunk_size {
        return Err(OpencodeConfigError::EmptyWhitespace);
    }
    Ok(PrepareUpdateBufferConfigOutput {
        identifier: input.identifier.trim().to_string(),
        content: input.content,
        embed: input.embed,
        strategy: input.strategy,
        chunk_size: input.chunk_size,
        overlap: input.overlap,
    })
}

/// Pure function to format the output data for update_buffer
pub fn format_update_buffer_output(input: FormatUpdateBufferOutputInput) -> FormatUpdateBufferOutputResult {
    match input.format {
        OutputFormat::Text => {
            let mut output = String::new();
            output.push_str(&format!(
                "Updated buffer '{}' ({} bytes)\n",
                input.buffer_name, input.content_size
            ));
            output.push_str(&format!(
                "Chunks: {} -> {} (using {} strategy)\n",
                input.old_chunk_count, input.new_chunk_count, input.strategy
            ));
            if let Some((count, model_name)) = input.embed_count {
                output.push_str(&format!(
                    "Embedded {} chunks using model '{}'\n",
                    count, model_name
                ));
            }
            FormatUpdateBufferOutputResult { output_message: output }
        }
        OutputFormat::Json | OutputFormat::Ndjson => {
            let json = serde_json::json!({
                "buffer_id": 0, // Fallback/resolved inside execution
                "buffer_name": input.buffer_name,
                "content_size": input.content_size,
                "old_chunk_count": input.old_chunk_count,
                "new_chunk_count": input.new_chunk_count,
                "strategy": input.strategy,
                "embedded": input.embed_count.as_ref().map(|(count, model)| serde_json::json!({
                    "count": count,
                    "model": model
                }))
            });
            FormatUpdateBufferOutputResult {
                output_message: serde_json::to_string_pretty(&json).unwrap_or_default(),
            }
        }
    }
}

/// Relocated async execution handler for update_buffer
pub async fn cmd_update_buffer(
    db_path: &Path,
    config: PrepareUpdateBufferConfigOutput,
    format: OutputFormat,
) -> Result<String> {
    let mut storage = open_storage(db_path).await?;
    let buffer = resolve_buffer(&storage, &config.identifier).await?;
    let buffer_id = buffer
        .id
        .ok_or_else(|| CommandError::ExecutionFailed("Buffer has no ID".to_string()))?;
    let buffer_name = buffer.name.clone().unwrap_or_else(|| buffer_id.to_string());

    // Read content from stdin if not provided
    let new_content = if let Some(c) = config.content {
        c
    } else {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf).map_err(|e| {
            CommandError::ExecutionFailed(format!("Failed to read from stdin: {e}"))
        })?;
        buf
    };

    let content_size = new_content.len();

    // Get old chunk count for comparison
    let old_chunk_count = storage.chunk_count(buffer_id).await?;

    // Delete existing chunks
    storage.delete_chunks(buffer_id).await?;

    // Update buffer content
    let updated_buffer = Buffer {
        id: Some(buffer_id),
        name: buffer.name.clone(),
        content: new_content.clone(),
        source: buffer.source.clone(),
        metadata: buffer.metadata.clone(),
        dependencies: None,
        dependents: None,
        internal_blocks: None,
        roles: None,
        context_embedding: None,
    };
    storage.update_buffer(&updated_buffer).await?;

    // Re-chunk the content
    let chunker = create_chunker(&config.strategy)?;
    let meta = ChunkerMetadata::with_size_and_overlap(config.chunk_size, config.overlap);
    let chunks = chunker.chunk(buffer_id, &new_content, Some(&meta))?;
    let new_chunk_count = chunks.len();
    storage.add_chunks(buffer_id, &chunks).await?;

    // Optionally embed the new chunks
    let embed_count = if config.embed {
        let embedder = crate::embedding::create_embedder(false)?;
        let count = crate::search::embed_buffer_chunks(&mut storage, embedder.as_ref(), buffer_id).await?;
        Some((count, embedder.model_name().to_string()))
    } else {
        None
    };

    let output_input = FormatUpdateBufferOutputInput {
        buffer_name,
        content_size,
        old_chunk_count,
        new_chunk_count,
        strategy: config.strategy,
        embed_count,
        format,
    };
    Ok(format_update_buffer_output(output_input).output_message)
}
