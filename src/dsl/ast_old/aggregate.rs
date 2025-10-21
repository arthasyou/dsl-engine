use std::collections::HashMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Aggregation configuration (S4 Aggregate)
///
/// Supports two strategies:
/// - Rule-based aggregation (default & backward-compatible): SQL-like join/resolve rules.
/// - LLM-based aggregation: delegate merging/normalization to a language model.
///
/// Backward compatibility:
/// - Old YAML that only contains `join_on`/`prefer_recent`/`drop_missing_rate_gt` will deserialize
///   into `Aggregate::RuleBased` automatically (untagged enum).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Aggregate {
    /// Deterministic, rule-driven aggregation.
    RuleBased(AggregateRuleBased),

    /// Delegate aggregation to a Large Language Model (LLM).
    LlmBased(AggregateLlmBased),
}

/// Rule-based aggregation config (deterministic & cheap).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AggregateRuleBased {
    /// Fields to join on (e.g., ["subject_id","date"])
    pub join_on: Vec<String>,

    /// Prefer recent data when conflicts (default: true)
    #[serde(default = "default_prefer_recent")]
    pub prefer_recent: bool,

    /// Drop columns with missing rate greater than threshold (0.0..=1.0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop_missing_rate_gt: Option<f64>,
}

/// LLM-based aggregation config (flexible but non-deterministic & costly).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AggregateLlmBased {
    /// Model identifier (e.g., "gpt-4o", "my-internal-model")
    pub model: String,

    /// Optional prompt template guiding how to merge/normalize.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_template: Option<String>,

    /// Expected output format from the LLM (default: json)
    #[serde(default)]
    pub output_format: AggregateOutputFormat,

    /// Extra params passed to the LLM/tooling (temperature, schema hints, etc.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<HashMap<String, serde_json::Value>>,
}

/// Output format for LLM-based aggregation.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AggregateOutputFormat {
    Json,
    Table,
    Markdown,
}

impl Default for AggregateOutputFormat {
    fn default() -> Self {
        AggregateOutputFormat::Json
    }
}

fn default_prefer_recent() -> bool {
    true
}
