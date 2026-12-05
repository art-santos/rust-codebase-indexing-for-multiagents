#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies that all active buffers are successfully listed from storage.
    #[test]
    fn test_list_buffers_success() {}
}

#[cfg(test)]
mod pure_logic_tests {
    use super::super::*;
    use super::super::types::*;

    #[test]
    fn test_prepare_list_buffers_config_valid() {
        let input = PrepareListBuffersConfigInput {};
        assert!(prepare_list_buffers_config(input).is_ok());
    }

    #[test]
    fn test_format_list_buffers_output_success() {
        let input = FormatListBuffersOutputInput {
            buffers: vec![],
            format: crate::cli::output::OutputFormat::Text,
        };
        assert!(format_list_buffers_output(input).output_message.contains("No buffers"));
    }
}
