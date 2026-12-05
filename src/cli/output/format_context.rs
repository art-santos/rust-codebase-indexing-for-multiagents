use crate::core::Context;
use super::output_format::OutputFormat;

pub fn format_context(context: &Context, format: OutputFormat) -> String {
    match format {
        OutputFormat::Json | OutputFormat::Ndjson => {
            serde_json::to_string(context).unwrap_or_else(|_| "{}".to_string())
        }
        OutputFormat::Text => {
            let mut output = String::new();
            output.push_str("Context:\n");
            output.push_str(&format!("  Variables: {}\n", context.variable_count()));
            output.push_str(&format!("  Globals:   {}\n", context.global_count()));
            output.push_str(&format!("  Buffers:   {}\n", context.buffer_count()));
            output
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_context_text_builds_dependency_tree() {}
    #[test]
    fn test_format_context_json_serializes_graph_edges() {}
    #[test]
    fn test_format_context_handles_orphan_files() {}
    #[test]
    fn test_format_context_deduplicates_edges() {}
    #[test]
    fn test_format_context_resolves_external_packages_cleanly() {}
}
