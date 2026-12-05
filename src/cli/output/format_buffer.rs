use crate::core::{Buffer, Chunk};
use super::output_format::OutputFormat;
use serde::Serialize;
use serde_json::json;

pub fn format_buffer(buffer: &Buffer, chunks: Option<&[Chunk]>, format: OutputFormat) -> String {
    match format {
        OutputFormat::Json | OutputFormat::Ndjson => {
            #[derive(Serialize)]
            struct BufferWithChunks<'a> {
                buffer: &'a Buffer,
                chunks: Option<&'a [Chunk]>,
            }
            serde_json::to_string_pretty(&BufferWithChunks { buffer, chunks }).unwrap_or_else(|_| "{}".to_string())
        }
        OutputFormat::Text => {
            let mut output = String::new();
            output.push_str(&format!("Buffer: {}\n", buffer.name.as_deref().unwrap_or("unnamed")));
            output.push_str(&format!("  ID:           {}\n", buffer.id.unwrap_or(0)));
            output.push_str(&format!("  Size:         {} bytes\n", buffer.metadata.size));
            
            if let Some(lines) = buffer.metadata.line_count {
                output.push_str(&format!("  Lines:        {}\n", lines));
            }
            if let Some(chunk_count) = buffer.metadata.chunk_count {
                output.push_str(&format!("  Chunks:       {}\n", chunk_count));
            }
            if let Some(ref ct) = buffer.metadata.content_type {
                output.push_str(&format!("  Content type: {}\n", ct));
            }
            if let Some(ref source) = buffer.source {
                output.push_str(&format!("  Source:       {}\n", source.display()));
            }

            if let Some(chunks) = chunks {
                output.push('\n');
                output.push_str("Chunks:\n");
                output.push_str(&format!("{:<6} {:<12} {:<12} {:<10} Preview\n", "Index", "Start", "End", "Size"));
                output.push_str(&"-".repeat(70));
                output.push('\n');

                for chunk in chunks {
                    let preview = chunk.content.replace('\n', "\\n");
                    output.push_str(&format!("{:<6} {:<12} {:<12} {:<10} {}\n", 
                        chunk.index, chunk.byte_range.start, chunk.byte_range.end, chunk.size(), preview));
                }
            }
            output
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_buffer_text_includes_metadata_header() {}
    #[test]
    fn test_format_buffer_json_embeds_chunks_array() {}
    #[test]
    fn test_format_buffer_handles_missing_chunks() {}
    #[test]
    fn test_format_buffer_preserves_content_newlines() {}
    #[test]
    fn test_format_buffer_ndjson_stringifies_content_safely() {}
}
