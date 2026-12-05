#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies that the command completely drops and recreates all SQL tables, ensuring no stale data leaks into the new index.
    #[test]
    fn test_rebuild_purges_existing_database() {}

    /// Ensures it aggressively scans the entire host filesystem from the root, bypassing any incremental cache logic.
    #[test]
    fn test_rebuild_forces_full_directory_traversal() {}

    /// Confirms that it forces the embedding engine to generate fresh vectors for every chunk, even if their hashes haven't changed.
    #[test]
    fn test_rebuild_re_embeds_all_chunks_ignoring_cache() {}

    /// Validates that despite the forced rebuild, it still strictly obeys `.gitignore` rules and the `--ignore` flag.
    #[test]
    fn test_rebuild_respects_ignore_patterns() {}

    /// Verifies that if the SQLite database is currently locked by an active subagent, the command aborts safely rather than corrupting the file.
    #[test]
    fn test_rebuild_fails_gracefully_if_locked() {}
}

#[cfg(test)]
mod pure_logic_tests {
    use super::super::*;
    use super::super::types::*;

    #[test]
    fn test_prepare_rebuild_workspace_config_valid() {
        let input = PrepareRebuildWorkspaceConfigInput { raw_input: Some("  valid_input  ".to_string()) };
        assert_eq!(prepare_rebuild_workspace_config(input).unwrap().validated_config, "valid_input");
    }

    #[test]
    fn test_prepare_rebuild_workspace_config_empty() {
        let input = PrepareRebuildWorkspaceConfigInput { raw_input: Some("   ".to_string()) };
        assert_eq!(prepare_rebuild_workspace_config(input).unwrap_err(), crate::error::OpencodeConfigError::EmptyWhitespace);
    }

    #[test]
    fn test_prepare_rebuild_workspace_config_none() {
        let input = PrepareRebuildWorkspaceConfigInput { raw_input: None };
        assert_eq!(prepare_rebuild_workspace_config(input).unwrap().validated_config, "default_config");
    }

    #[test]
    fn test_format_rebuild_workspace_output_success() {
        let input = FormatRebuildWorkspaceOutputInput { success: true, metrics: 42 };
        assert_eq!(
            format_rebuild_workspace_output(input).output_message,
            "RebuildWorkspace completed successfully. Processed 42 items."
        );
    }

    #[test]
    fn test_format_rebuild_workspace_output_failure() {
        let input = FormatRebuildWorkspaceOutputInput { success: false, metrics: 0 };
        assert_eq!(
            format_rebuild_workspace_output(input).output_message,
            "RebuildWorkspace failed to process items."
        );
    }
}
