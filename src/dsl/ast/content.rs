use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Content extraction specification (S2 Extract)
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentSpec {
    /// Extract metadata
    Meta,

    /// Extract specific metrics
    Metrics {
        names: Vec<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        scope: Option<ContentScope>, // 可选作用域
    },

    /// Extract time series data
    Timeseries {
        metric: String,
        since_days: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        scope: Option<ContentScope>, // 可选作用域
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ContentScope {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_ids: Option<Vec<String>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_tags: Option<Vec<String>>,
}
