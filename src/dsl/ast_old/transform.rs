use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Transformation specifications (S3 Transform)
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Transforms {
    /// Privacy level (L1, L2, L3, etc.)
    pub privacy_level: String,

    /// Transformation rules to apply
    pub rules: Vec<TransformRule>,
}

/// Individual transformation rules
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum TransformRule {
    /// Mask specific fields
    Mask { 
        mask: Vec<String> 
    },

    /// Round numeric values
    Round { 
        round: RoundConfig 
    },

    /// Unit conversion
    UnitConvert {
        unit_convert: HashMap<String, String>,
    },

    /// Normality check
    Normality { 
        normality: NormalityConfig 
    },
}

/// Rounding configuration
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RoundConfig {
    pub amount: u8,
}

/// Normality check configuration
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct NormalityConfig {
    pub metric: String,
    pub ref_range: [f64; 2],
}