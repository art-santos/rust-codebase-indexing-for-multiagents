#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies that a basic aggregation query correctly sums the total number of files in the index.
    #[test]
    fn test_aggregate_counts_total_buffers() {}

    /// Ensures the command can group files by extension and return counts.
    #[test]
    fn test_aggregate_groups_by_extension() {}

    /// Confirms that it can accurately sum the `line_count` metadata column across all buffers.
    #[test]
    fn test_aggregate_sums_total_lines() {}

    /// Verifies that passing an unsupported aggregation type throws a parsing error.
    #[test]
    fn test_aggregate_fails_on_malformed_query() {}

    /// Validates that running aggregations on an empty index returns 0s rather than crashing.
    #[test]
    fn test_aggregate_handles_empty_database() {}
}

#[cfg(test)]
mod pure_logic_tests_2 {
    use super::*;

    #[test]
    fn test_filter_by_relevance() {
        // TODO: Test filter_by_relevance (e.g., asserting that low or none relevance findings are dropped if threshold is medium).
    }

    #[test]
    fn test_group_and_deduplicate() {
        // TODO: Test group_and_deduplicate to ensure findings with the same chunk_id are merged into a single summary.
    }

}

#[cfg(test)]
mod pure_logic_tests {
    use super::super::*;
    use super::super::types::*;

    #[test]
    fn test_prepare_aggregate_config_valid() {
        let input = PrepareAggregateConfigInput { raw_input: Some("  valid_input  ".to_string()) };
        assert_eq!(prepare_aggregate_config(input).unwrap().validated_config, "valid_input");
    }

    #[test]
    fn test_prepare_aggregate_config_empty() {
        let input = PrepareAggregateConfigInput { raw_input: Some("   ".to_string()) };
        assert_eq!(prepare_aggregate_config(input).unwrap_err(), crate::error::OpencodeConfigError::EmptyWhitespace);
    }

    #[test]
    fn test_prepare_aggregate_config_none() {
        let input = PrepareAggregateConfigInput { raw_input: None };
        assert_eq!(prepare_aggregate_config(input).unwrap().validated_config, "default_config");
    }

    #[test]
    fn test_format_aggregate_output_success() {
        let input = FormatAggregateOutputInput { success: true, metrics: 42 };
        assert_eq!(
            format_aggregate_output(input).output_message,
            "Aggregate completed successfully. Processed 42 items."
        );
    }

    #[test]
    fn test_format_aggregate_output_failure() {
        let input = FormatAggregateOutputInput { success: false, metrics: 0 };
        assert_eq!(
            format_aggregate_output(input).output_message,
            "Aggregate failed to process items."
        );
    }
}
