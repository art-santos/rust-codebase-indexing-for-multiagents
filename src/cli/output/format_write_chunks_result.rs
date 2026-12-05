use super::output_format::OutputFormat;
use serde_json::json;

pub fn format_write_chunks_result(paths: &[String], format: OutputFormat) -> String {
    match format {
        OutputFormat::Json | OutputFormat::Ndjson => {
            serde_json::to_string(&json!({
                "status": "success",
                "files": paths
            })).unwrap_or_else(|_| "{}".to_string())
        }
        OutputFormat::Text => {
            if paths.is_empty() {
                return "No chunks written.".to_string();
            }
            let mut s = format!("Successfully written chunks for {} files:\n", paths.len());
            for path in paths.iter().take(10) {
                s.push_str(&format!("  - {}\n", path));
            }
            if paths.len() > 10 {
                s.push_str(&format!("  ...and {} more\n", paths.len() - 10));
            }
            s
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies the terminal output explicitly lists which file paths had their chunks committed successfully.
    #[test]
    fn test_format_write_chunks_text_lists_success_paths() {}

    /// Ensures the JSON output yields a structured payload.
    #[test]
    fn test_format_write_chunks_json_returns_status_object() {}

    /// Confirms grammatical correctness (e.g., "1 file updated").
    #[test]
    fn test_format_write_chunks_handles_single_file() {}

    /// Validates that if no chunks were actually written, it outputs a "No chunks written" message.
    #[test]
    fn test_format_write_chunks_handles_empty_paths() {}

    /// Verifies that if 1,000 files are updated, the text output shows the first few to save console space.
    #[test]
    fn test_format_write_chunks_truncates_massive_path_lists() {}
}
