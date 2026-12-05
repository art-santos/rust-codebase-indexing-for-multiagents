#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_variable() {
        // Placeholder test
    }
}

#[cfg(test)]
mod pure_logic_tests_2 {
    use super::*;

    #[test]
    fn test_kv_lifecycle_integration() {
        // TODO: Test the lifecycle: Set Key -> Get Key -> Verify Match -> Delete Key -> Get Key -> Verify Null.
    }

}

#[cfg(test)]
mod pure_logic_tests {
    use super::super::*;
    use super::super::types::*;

    #[test]
    fn test_prepare_variable_config_valid() {
        let input = PrepareVariableConfigInput { raw_input: Some("  valid_input  ".to_string()) };
        assert_eq!(prepare_variable_config(input).unwrap().validated_config, "valid_input");
    }

    #[test]
    fn test_prepare_variable_config_empty() {
        let input = PrepareVariableConfigInput { raw_input: Some("   ".to_string()) };
        assert_eq!(prepare_variable_config(input).unwrap_err(), crate::error::OpencodeConfigError::EmptyWhitespace);
    }

    #[test]
    fn test_prepare_variable_config_none() {
        let input = PrepareVariableConfigInput { raw_input: None };
        assert_eq!(prepare_variable_config(input).unwrap().validated_config, "default_config");
    }

    #[test]
    fn test_format_variable_output_success() {
        let input = FormatVariableOutputInput { success: true, metrics: 42 };
        assert_eq!(
            format_variable_output(input).output_message,
            "Variable completed successfully. Processed 42 items."
        );
    }

    #[test]
    fn test_format_variable_output_failure() {
        let input = FormatVariableOutputInput { success: false, metrics: 0 };
        assert_eq!(
            format_variable_output(input).output_message,
            "Variable failed to process items."
        );
    }
}
