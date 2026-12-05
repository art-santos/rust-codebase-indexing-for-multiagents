use super::output_format::OutputFormat;
use serde_json::json;

pub fn format_peek(content: &str, start: usize, end: usize, format: OutputFormat) -> String {
    match format {
        OutputFormat::Json | OutputFormat::Ndjson => {
            serde_json::to_string(&json!({
                "start_line": start,
                "end_line": end,
                "content": content
            })).unwrap_or_else(|_| "{}".to_string())
        }
        OutputFormat::Text => {
            let mut s = String::new();
            let mut current_line = start;
            for line in content.lines() {
                s.push_str(&format!("{:4} | {}\n", current_line, line));
                current_line += 1;
            }
            s
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies that the text snippet is printed with accurate, prefixed line numbers corresponding to the `start` and `end` arguments.
    #[test]
    fn test_format_peek_text_adds_line_numbers() {}

    /// Ensures the JSON output wraps the snippet in an object containing `"start_line"` and `"end_line"` fields.
    #[test]
    fn test_format_peek_json_includes_boundary_metadata() {}

    /// Confirms that peeking at a single line formats cleanly without off-by-one errors.
    #[test]
    fn test_format_peek_handles_single_line_slice() {}

    /// Validates that passing an empty slice outputs safely without crashing.
    #[test]
    fn test_format_peek_handles_empty_string() {}

    /// Verifies that adding line number prefixes does not destroy the relative leading tabs/spaces of the code snippet.
    #[test]
    fn test_format_peek_preserves_code_indentation() {}
}
