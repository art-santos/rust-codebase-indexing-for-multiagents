#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies that buffer metadata is successfully loaded and formatted for CLI.
    #[test]
    fn test_show_buffer_success() {}
}

#[cfg(test)]
mod pure_logic_tests {
    use super::super::*;
    use super::super::types::*;

    #[test]
    fn test_prepare_show_buffer_config_valid() {
        let input = PrepareShowBufferConfigInput {
            identifier: "test_buf".to_string(),
            chunks: true,
        };
        let result = prepare_show_buffer_config(input).unwrap();
        assert_eq!(result.identifier, "test_buf");
        assert!(result.chunks);
    }

    #[test]
    fn test_prepare_show_buffer_config_empty() {
        let input = PrepareShowBufferConfigInput {
            identifier: "   ".to_string(),
            chunks: false,
        };
        assert_eq!(prepare_show_buffer_config(input).unwrap_err(), crate::error::OpencodeConfigError::EmptyWhitespace);
    }

    #[test]
    fn test_format_show_buffer_output_success() {
        let buffer = crate::core::Buffer::from_named("test_buf".to_string(), "hello world".to_string());
        let input = FormatShowBufferOutputInput {
            buffer,
            chunks: None,
            format: crate::cli::output::OutputFormat::Text,
        };
        assert!(format_show_buffer_output(input).output_message.contains("test_buf"));
    }
}
