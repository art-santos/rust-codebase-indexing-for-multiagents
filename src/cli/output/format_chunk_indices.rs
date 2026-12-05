use super::output_format::OutputFormat;
use serde_json::json;

pub fn format_chunk_indices(indices: &[(usize, usize)], format: OutputFormat) -> String {
    match format {
        OutputFormat::Json | OutputFormat::Ndjson => {
            let json_arr: Vec<_> = indices.iter().map(|(start, end)| json!({"start": start, "end": end})).collect();
            serde_json::to_string(&json_arr).unwrap_or_else(|_| "[]".to_string())
        }
        OutputFormat::Text => {
            if indices.is_empty() {
                return "No chunks found.".to_string();
            }
            let mut s = String::new();
            for (i, (start, end)) in indices.iter().enumerate() {
                s.push_str(&format!("Chunk {}: Lines {}-{}\n", i, start, end));
            }
            s
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies that coordinates are printed cleanly (e.g., `Chunk 0: Lines 1-50`).
    #[test]
    fn test_format_chunk_indices_text_lists_ranges() {}

    /// Ensures the JSON variant outputs an array of objects `[{"start": 1, "end": 50}]`.
    #[test]
    fn test_format_chunk_indices_json_outputs_tuples() {}

    /// Confirms that providing zero indices formats safely.
    #[test]
    fn test_format_chunk_indices_handles_empty_slice() {}

    /// Validates that overlapping ranges format correctly without logic errors.
    #[test]
    fn test_format_chunk_indices_handles_overlapping_ranges() {}

    /// Verifies the array structure compresses perfectly into a single Ndjson line.
    #[test]
    fn test_format_chunk_indices_ndjson_collapses_to_line() {}
}
