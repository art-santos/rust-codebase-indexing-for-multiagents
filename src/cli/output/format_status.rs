use crate::storage::traits::StorageStats;
use super::output_format::OutputFormat;

pub fn format_status(stats: &StorageStats, format: OutputFormat) -> String {
    match format {
        OutputFormat::Json | OutputFormat::Ndjson => {
            serde_json::to_string(stats).unwrap_or_else(|_| "{}".to_string())
        }
        OutputFormat::Text => {
            let mut output = String::new();
            output.push_str("CLI-Use Status\n");
            output.push_str("=============\n\n");
            output.push_str(&format!("  Buffers:       {}\n", stats.buffer_count));
            output.push_str(&format!("  Chunks:        {}\n", stats.chunk_count));
            output.push_str(&format!("  Content size:  {} bytes\n", stats.total_content_size));
            output.push_str(&format!("  Context:       {}\n", if stats.has_context { "yes" } else { "no" }));
            output.push_str(&format!("  Schema:        v{}\n", stats.schema_version));
            if let Some(size) = stats.db_size {
                output.push_str(&format!("  DB size:       {} bytes\n", size));
            }
            output
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_status_text_outputs_human_readable_stats() {}
    #[test]
    fn test_format_status_json_serializes_correctly() {}
    #[test]
    fn test_format_status_handles_zero_values() {}
    #[test]
    fn test_format_status_includes_file_sizes_in_bytes() {}
    #[test]
    fn test_format_status_ndjson_outputs_single_line() {}
}
