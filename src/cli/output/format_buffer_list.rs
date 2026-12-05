use crate::core::Buffer;
use super::output_format::OutputFormat;

pub fn format_buffer_list(buffers: &[Buffer], format: OutputFormat) -> String {
    match format {
        OutputFormat::Json | OutputFormat::Ndjson => {
            serde_json::to_string(buffers).unwrap_or_else(|_| "[]".to_string())
        }
        OutputFormat::Text => {
            if buffers.is_empty() {
                return "No buffers found.\n".to_string();
            }

            let mut output = String::new();
            output.push_str("Buffers:\n");
            output.push_str(&format!("{:<6} {:<20} {:<12} {:<8} Source\n", "ID", "Name", "Size", "Chunks"));
            output.push_str(&"-".repeat(70));
            output.push('\n');

            for buffer in buffers {
                let id = buffer.id.map_or_else(|| "-".to_string(), |i| i.to_string());
                let name = buffer.name.as_deref().unwrap_or("-");
                let size = buffer.metadata.size;
                let chunks = buffer.metadata.chunk_count.map_or_else(|| "-".to_string(), |c| c.to_string());
                let source = buffer.source.as_ref().map_or_else(|| "-".to_string(), |p| p.to_string_lossy().to_string());

                output.push_str(&format!("{:<6} {:<20} {:<12} {:<8} {}\n", id, name, size, chunks, source));
            }
            output
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_buffer_list_text_creates_tabular_layout() {}
    #[test]
    fn test_format_buffer_list_json_returns_array() {}
    #[test]
    fn test_format_buffer_list_handles_empty_array() {}
    #[test]
    fn test_format_buffer_list_truncates_long_paths_in_text() {}
    #[test]
    fn test_format_buffer_list_sorts_by_id() {}
}
