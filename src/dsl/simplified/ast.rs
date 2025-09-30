use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Simplified Recipe format for easier user interaction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimplifiedRecipe {
    /// Mode/version (e.g., "recipe_v0")
    pub mode: String,
    
    /// Template to use (e.g., "clinic_brief@v3")
    #[serde(rename = "use")]
    pub use_template: String,
    
    /// Data source IDs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ids: Option<Vec<String>>,
    
    /// Data source tags
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    
    /// Time range start (Unix timestamp)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<i64>,
    
    /// Time range end (Unix timestamp)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<i64>,
    
    /// Privacy level (L1, L2, L3, L4)
    #[serde(default = "default_privacy")]
    pub privacy: String,
    
    /// Aggregation strategy
    #[serde(default)]
    pub aggregate: AggregateStrategy,
    
    /// Recipient ID for watermarking
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient_id: Option<String>,
    
    /// Optional LLM input/prompt
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm_input: Option<String>,
    
    /// Custom fields for template-specific data
    #[serde(flatten)]
    pub custom: HashMap<String, serde_json::Value>,
}

/// Aggregation strategy for simplified recipe
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AggregateStrategy {
    #[default]
    Rule,
    Llm,
}

fn default_privacy() -> String {
    "L2".to_string()
}

/// Template reference with version
#[derive(Debug, Clone)]
pub struct TemplateRef {
    pub name: String,
    pub version: Option<String>,
}

impl TemplateRef {
    pub fn parse(s: &str) -> Self {
        if let Some(pos) = s.find('@') {
            Self {
                name: s[..pos].to_string(),
                version: Some(s[pos + 1..].to_string()),
            }
        } else {
            Self {
                name: s.to_string(),
                version: None,
            }
        }
    }
}