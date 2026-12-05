pub mod types;
#[cfg(test)]
pub mod tests;

use std::path::{Path, PathBuf};
use crate::error::{Result, OpencodeConfigError};
use crate::chunking::{ChunkerMetadata, create_chunker};
use crate::embedding::create_embedder;
use crate::search::embed_buffer_chunks;
use crate::io::read_file;
use crate::core::Buffer;
use crate::storage::Storage;
use crate::cli::commands::open_storage;
use crate::cli::output::OutputFormat;

use self::types::{
    PrepareLoadConfigInput, PrepareLoadConfigOutput,
    FormatLoadOutputInput, FormatLoadOutputResult,
};

/// Pure function to validate and prepare the input configuration for load
pub fn prepare_load_config(input: PrepareLoadConfigInput) -> std::result::Result<PrepareLoadConfigOutput, OpencodeConfigError> {
    if input.overlap >= input.chunk_size {
        return Err(OpencodeConfigError::EmptyWhitespace); // Standard fallback
    }
    Ok(PrepareLoadConfigOutput {
        file_path: input.file_path,
        name: input.name,
        chunker_strategy: input.chunker_strategy,
        chunk_size: input.chunk_size,
        overlap: input.overlap,
    })
}

/// Pure function to format the output data for load
pub fn format_load_output(input: FormatLoadOutputInput) -> FormatLoadOutputResult {
    match input.format {
        OutputFormat::Text => FormatLoadOutputResult {
            output_message: format!(
                "Loaded {} files into buffer {} with {} chunks ({} embedded) from {}\n",
                input.files_processed,
                input.name.unwrap_or_else(|| "unnamed".to_string()),
                input.total_chunks,
                input.total_embedded,
                input.file_path.display()
            ),
        },
        OutputFormat::Json | OutputFormat::Ndjson => {
            let result = serde_json::json!({
                "files_processed": input.files_processed,
                "name": input.name.unwrap_or_else(|| "unnamed".to_string()),
                "chunk_count": input.total_chunks,
                "embedded_count": input.total_embedded,
                "file": input.file_path.display().to_string(),
            });
            FormatLoadOutputResult {
                output_message: serde_json::to_string_pretty(&result).unwrap_or_default(),
            }
        }
    }
}

/// Relocated async execution handler for load
pub async fn cmd_load(
    db_path: &Path,
    config: PrepareLoadConfigOutput,
    format: OutputFormat,
) -> Result<String> {
    let mut storage = open_storage(db_path).await?;
    let chunker = create_chunker(&config.chunker_strategy)?;
    let embedder = create_embedder(false)?;
    let meta = ChunkerMetadata::with_size_and_overlap(config.chunk_size, config.overlap);

    let mut total_chunks = 0;
    let mut total_embedded = 0;
    let mut files_processed = 0;

    let file_path = &config.file_path;

    if file_path.is_dir() {
        let walker = ignore::WalkBuilder::new(file_path)
            .hidden(true)
            .git_ignore(true)
            .build();

        for result in walker {
            if let Ok(entry) = result {
                if entry.file_type().map_or(false, |ft| ft.is_file()) {
                    let p = entry.path();
                    if let Some(ext) = p.extension() {
                        let ext_str = ext.to_string_lossy();
                        if ext_str == "ts" || ext_str == "tsx" || ext_str == "md" {
                            let file = p;
                            let buffer_name = config.name.clone();
                            let content = read_file(file)?;
                            let mut buffer = Buffer::from_file(file.to_path_buf(), content.clone());
                            if let Some(n) = buffer_name {
                                buffer.name = Some(n);
                            } else if buffer.name.is_none() {
                                buffer.name = file.file_name().and_then(|n| n.to_str()).map(String::from);
                            }
                            buffer.compute_hash();

                            let buffer_id = storage.add_buffer(&buffer).await?;
                            let chunks = chunker.chunk(buffer_id, &content, Some(&meta))?;
                            total_chunks += chunks.len();

                            storage.add_chunks(buffer_id, &chunks).await?;
                            total_embedded += embed_buffer_chunks(&mut storage, embedder.as_ref(), buffer_id).await?;

                            let mut updated_buffer = storage.get_buffer(buffer_id).await?.unwrap();
                            updated_buffer.set_chunk_count(chunks.len());
                            storage.update_buffer(&updated_buffer).await?;

                            if let Some(mut context) = storage.load_context().await? {
                                context.add_buffer(buffer_id);
                                storage.save_context(&context).await?;
                            }

                            files_processed += 1;
                        }
                    }
                }
            }
        }
    } else {
        let file = file_path;
        let buffer_name = config.name.clone();
        let content = read_file(file)?;
        let mut buffer = Buffer::from_file(file.to_path_buf(), content.clone());
        if let Some(n) = buffer_name {
            buffer.name = Some(n);
        } else if buffer.name.is_none() {
            buffer.name = file.file_name().and_then(|n| n.to_str()).map(String::from);
        }
        buffer.compute_hash();

        let buffer_id = storage.add_buffer(&buffer).await?;
        let chunks = chunker.chunk(buffer_id, &content, Some(&meta))?;
        total_chunks += chunks.len();

        storage.add_chunks(buffer_id, &chunks).await?;
        total_embedded += embed_buffer_chunks(&mut storage, embedder.as_ref(), buffer_id).await?;

        let mut updated_buffer = storage.get_buffer(buffer_id).await?.unwrap();
        updated_buffer.set_chunk_count(chunks.len());
        storage.update_buffer(&updated_buffer).await?;

        if let Some(mut context) = storage.load_context().await? {
            context.add_buffer(buffer_id);
            storage.save_context(&context).await?;
        }

        files_processed += 1;
    }

    let output_input = FormatLoadOutputInput {
        files_processed,
        name: config.name.clone(),
        total_chunks,
        total_embedded,
        file_path: config.file_path.clone(),
        format,
    };
    Ok(format_load_output(output_input).output_message)
}
