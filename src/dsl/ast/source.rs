use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Source selection criteria (S1 Select)
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Sources {
    /// Select sources by explicit IDs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_ids: Option<Vec<String>>,

    /// Select sources by tags
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_tags: Option<Vec<String>>,

    /// Time range filter
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_range: Option<TimeRange>,

    /// Deduplication strategy
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dedupe: Option<DedupeStrategy>,
}

/// Time range specification
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct TimeRange {
    pub from: i64,
    pub to: i64,
}

/// Deduplication strategies
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DedupeStrategy {
    PayloadHash,
    ContentHash,
    ById,
}