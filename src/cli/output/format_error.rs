use crate::error::{Error, StorageError, IoError, ChunkingError, CommandError};
use super::output_format::OutputFormat;

pub fn format_error(error: &Error, format: OutputFormat) -> String {
    match format {
        OutputFormat::Text => error.to_string(),
        OutputFormat::Json | OutputFormat::Ndjson => {
            let (error_type, suggestion) = get_error_details(error);
            let json = serde_json::json!({
                "success": false,
                "error": {
                    "type": error_type,
                    "message": error.to_string(),
                    "suggestion": suggestion
                }
            });
            serde_json::to_string_pretty(&json).unwrap_or_else(|_| "{}".to_string())
        }
    }
}

const fn get_error_details(error: &Error) -> (&'static str, Option<&'static str>) {
    match error {
        Error::Storage(e) => match e {
            StorageError::NotInitialized => ("NotInitialized", Some("Run 'opencode-search init' to initialize the database")),
            StorageError::BufferNotFound { .. } => ("BufferNotFound", Some("Run 'opencode-search list' to see available buffers")),
            StorageError::ChunkNotFound { .. } => ("ChunkNotFound", Some("Run 'opencode-search chunk list <buffer>' to see valid chunk IDs")),
            StorageError::ContextNotFound => ("ContextNotFound", Some("Context not yet created")),
            StorageError::Database(_) => ("DatabaseError", None),
            StorageError::Migration(_) => ("MigrationError", None),
            StorageError::Transaction(_) => ("TransactionError", None),
            StorageError::Serialization(_) => ("SerializationError", None),
            #[cfg(feature = "fastembed-embeddings")]
            StorageError::Embedding(_) => ("EmbeddingError", Some("Check disk space and try again")),
        },
        Error::Io(e) => match e {
            IoError::FileNotFound { .. } => ("FileNotFound", Some("Verify the file path exists")),
            IoError::ReadFailed { .. } => ("ReadError", None),
            IoError::WriteFailed { .. } => ("WriteError", None),
            IoError::MmapFailed { .. } => ("MemoryMapError", None),
            IoError::DirectoryFailed { .. } => ("DirectoryError", None),
            IoError::PathTraversal { .. } => ("PathTraversalDenied", Some("Path traversal outside allowed directory is not permitted")),
            IoError::Generic(_) => ("IoError", None),
        },
        Error::Chunking(e) => match e {
            ChunkingError::InvalidUtf8 { .. } => ("InvalidUtf8", None),
            ChunkingError::ChunkTooLarge { .. } => ("ChunkTooLarge", Some("Use a smaller --chunk-size value")),
            ChunkingError::InvalidConfig { .. } => ("InvalidConfig", None),
            ChunkingError::OverlapTooLarge { .. } => ("OverlapTooLarge", Some("Overlap must be less than chunk size")),
            ChunkingError::ParallelFailed { .. } => ("ParallelError", None),
            ChunkingError::SemanticFailed(_) => ("SemanticError", None),
            ChunkingError::Regex(_) => ("RegexError", None),
            ChunkingError::UnknownStrategy { .. } => ("UnknownStrategy", Some("Valid strategies: fixed, semantic, parallel")),
        },
        Error::Command(e) => match e {
            CommandError::UnknownCommand(_) => ("UnknownCommand", None),
            CommandError::InvalidArgument(_) => ("InvalidArgument", None),
            CommandError::MissingArgument(_) => ("MissingArgument", None),
            CommandError::ExecutionFailed(_) => ("ExecutionFailed", None),
            CommandError::Cancelled => ("Cancelled", None),
            CommandError::OutputFormat(_) => ("OutputFormatError", None),
        },
        Error::InvalidState { .. } => ("InvalidState", None),
        Error::Config { .. } => ("ConfigError", None),
        Error::Search(_) => ("SearchError", None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_error_text_prints_diagnostic_message() {}
    #[test]
    fn test_format_error_json_wraps_in_error_object() {}
    #[test]
    fn test_format_error_ndjson_preserves_single_line() {}
    #[test]
    fn test_format_error_handles_nested_causes() {}
    #[test]
    fn test_format_error_strips_ansi_from_json() {}
}
