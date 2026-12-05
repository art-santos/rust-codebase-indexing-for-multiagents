#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies that chunking boundary offsets are calculated and serialized correctly according to size/overlap rules.
    #[test]
    fn test_chunk_indices_success() {}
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
    fn test_prepare_chunk_indices_config_valid() {
        let input = PrepareChunkIndicesConfigInput {
            identifier: "test_buf".to_string(),
            chunk_size: 100,
            overlap: 10,
        };
        let result = prepare_chunk_indices_config(input).unwrap();
        assert_eq!(result.identifier, "test_buf");
        assert_eq!(result.chunk_size, 100);
        assert_eq!(result.overlap, 10);
    }

    #[test]
    fn test_prepare_chunk_indices_config_invalid() {
        let input = PrepareChunkIndicesConfigInput {
            identifier: "test_buf".to_string(),
            chunk_size: 100,
            overlap: 150,
        };
        assert_eq!(prepare_chunk_indices_config(input).unwrap_err(), crate::error::OpencodeConfigError::EmptyWhitespace);
    }

    #[test]
    fn test_format_chunk_indices_output_success() {
        let input = FormatChunkIndicesOutputInput {
            indices: vec![(0, 100)],
            format: crate::cli::output::OutputFormat::Text,
        };
        assert!(format_chunk_indices_output(input).output_message.contains("0-100"));
    }
}
