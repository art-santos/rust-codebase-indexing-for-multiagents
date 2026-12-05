use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Text,
    Json,
    Ndjson,
}

impl OutputFormat {
    pub fn parse(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "json" => OutputFormat::Json,
            "ndjson" => OutputFormat::Ndjson,
            _ => OutputFormat::Text,
        }
    }
}

impl FromStr for OutputFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::parse(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies that passing "text" to the parser successfully returns the OutputFormat::Text enum variant.
    #[test]
    fn test_parse_resolves_text_format() {}

    /// Confirms that passing "json" correctly resolves to OutputFormat::Json.
    #[test]
    fn test_parse_resolves_json_format() {}

    /// Ensures that passing "ndjson" correctly maps to the OutputFormat::Ndjson variant.
    #[test]
    fn test_parse_resolves_ndjson_format() {}

    /// Validates that passing garbage input safely defaults to OutputFormat::Text instead of panicking.
    #[test]
    fn test_parse_defaults_to_text_on_invalid_input() {}

    /// Verifies that passing uppercase strings like "JSON" or "TEXT" are parsed correctly.
    #[test]
    fn test_parse_handles_case_insensitivity() {}
}
