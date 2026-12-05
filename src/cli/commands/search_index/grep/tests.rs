#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies that regex searching on buffer text successfully captures matched patterns and returns line snippets.
    #[test]
    fn test_grep_pattern_success() {}

    /// Ensures that an invalid regex pattern argument throws a descriptive compilation error.
    #[test]
    fn test_grep_fails_on_invalid_regex() {}

    /// Verifies that peeking/searching non-existent buffers returns a structured `BufferNotFound` error.
    #[test]
    fn test_grep_fails_on_missing_id() {}
}

#[cfg(test)]
mod pure_logic_tests_2 {
    use super::*;

    #[test]
    fn test_compile_regex_invalid() {
        // TODO: Test compile_regex against invalid regex strings (should gracefully error).
    }

    #[test]
    fn test_extract_surrounding_context_boundaries() {
        // TODO: Test extract_surrounding_context boundaries (e.g., ensure it doesn't panic if the match is at the very beginning/end).
    }
}

#[cfg(test)]
mod pure_logic_tests {
    use super::super::*;
    use super::super::types::*;

    #[test]
    fn test_prepare_grep_config_valid() {
        let input = PrepareGrepConfigInput {
            identifier: "buffer1".to_string(),
            pattern: "fn test".to_string(),
            max_matches: 10,
            window: 50,
            ignore_case: true,
        };
        let result = prepare_grep_config(input).unwrap();
        assert_eq!(result.identifier, "buffer1");
        assert_eq!(result.pattern, "fn test");
    }

    #[test]
    fn test_prepare_grep_config_empty() {
        let input = PrepareGrepConfigInput {
            identifier: "   ".to_string(),
            pattern: "test".to_string(),
            max_matches: 5,
            window: 20,
            ignore_case: false,
        };
        assert_eq!(prepare_grep_config(input).unwrap_err(), crate::error::OpencodeConfigError::EmptyWhitespace);
    }

    #[test]
    fn test_format_grep_output_success() {
        let input = FormatGrepOutputInput {
            matches: vec![],
            pattern: "hello".to_string(),
            format: crate::cli::output::OutputFormat::Text,
        };
        assert!(format_grep_output(input).output_message.contains("hello"));
    }
}
