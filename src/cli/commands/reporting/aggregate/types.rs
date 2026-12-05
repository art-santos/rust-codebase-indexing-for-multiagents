use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AggregateArgs {
    pub buffer: Option<String>,
    pub min_relevance: String,
    pub group_by: String,
    pub sort_by: String,
    pub output_buffer: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AnalystFinding {
    pub chunk_id: i64,
    pub relevance: String,
    pub findings: Vec<String>,
    pub summary: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AggregatedReport {
    pub total_processed: usize,
    pub grouped_findings: std::collections::HashMap<String, Vec<AnalystFinding>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AggregatedFinding { pub group_key: String, pub merged_summary: String, pub count: usize }
// Pipeline: AggregateArgs -> Vec<AnalystFinding> -> Vec<AggregatedFinding> -> AggregateResponse


#[derive(Debug, Clone, PartialEq)]
pub struct PrepareAggregateConfigInput {
    pub raw_input: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrepareAggregateConfigOutput {
    pub validated_config: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatAggregateOutputInput {
    pub success: bool,
    pub metrics: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatAggregateOutputResult {
    pub output_message: String,
}
