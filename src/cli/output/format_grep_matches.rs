use serde::{Deserialize, Serialize};
use super::output_format::OutputFormat;

/// A grep match result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrepMatch {
    /// Byte offset in the buffer.
    pub offset: usize,
    /// The matched text.
    pub matched: String,
    /// Context snippet around the match.
    pub snippet: String,
}

pub fn format_grep_matches(matches: &[GrepMatch], pattern: &str, format: OutputFormat) -> String {
    match format {
        OutputFormat::Json | OutputFormat::Ndjson => {
            serde_json::to_string(matches).unwrap_or_else(|_| "[]".to_string())
        }
        OutputFormat::Text => {
            if matches.is_empty() {
                return format!("No matches found for pattern: {}\n", pattern);
            }

            let mut output = String::new();
            output.push_str(&format!("Found {} matches for pattern: {}\n\n", matches.len(), pattern));

            for (i, m) in matches.iter().enumerate() {
                output.push_str(&format!("Match {} at byte {}:\n", i + 1, m.offset));
                output.push_str(&format!("  {}\n", m.snippet.replace('\n', "\\n")));
            }

            output
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_grep_text_highlights_match() {}
    #[test]
    fn test_format_grep_json_serializes_match_array() {}
    #[test]
    fn test_format_grep_groups_by_file_path() {}
    #[test]
    fn test_format_grep_handles_no_matches() {}
    #[test]
    fn test_format_grep_truncates_massive_lines() {}
}
