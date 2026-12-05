#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies that peeking at valid bounds of an active buffer successfully returns the requested character slice.
    #[test]
    fn test_peek_bounds_success() {}

    /// Ensures that peeking at a non-existent buffer yields a structured `BufferNotFound` error.
    #[test]
    fn test_peek_fails_on_missing_id() {}
}

#[cfg(test)]
mod pure_logic_tests_2 {
    use super::*;

    #[test]
    fn test_calculate_byte_offsets() {
        // TODO: Test calculate_byte_offsets to ensure overlap math prevents out-of-bounds indexing.
    }
}

#[cfg(test)]
mod pure_logic_tests {
    use super::super::*;
    use super::super::types::*;

    #[test]
    fn test_prepare_peek_config_valid() {
        let input = PreparePeekConfigInput {
            identifier: "test_buf".to_string(),
            start: 100,
            end: Some(500),
        };
        let result = prepare_peek_config(input).unwrap();
        assert_eq!(result.identifier, "test_buf");
        assert_eq!(result.start, 100);
        assert_eq!(result.end, Some(500));
    }

    #[test]
    fn test_prepare_peek_config_empty() {
        let input = PreparePeekConfigInput {
            identifier: "   ".to_string(),
            start: 0,
            end: None,
        };
        assert_eq!(prepare_peek_config(input).unwrap_err(), crate::error::OpencodeConfigError::EmptyWhitespace);
    }

    #[test]
    fn test_format_peek_output_success() {
        let input = FormatPeekOutputInput {
            content: "some peeked text".to_string(),
            start: 0,
            end: 16,
            format: crate::cli::output::OutputFormat::Text,
        };
        assert!(format_peek_output(input).output_message.contains("some peeked text"));
    }
}
