use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{
    aggregate::Aggregate, content::ContentSpec, render::Render, source::Sources,
    transform::Transforms,
};

/// Root AST node for the DSL recipe
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Recipe {
    /// DSL version identifier
    pub version: String,

    /// Unique identifier for this recipe
    pub id: String,

    /// Human-readable purpose description
    pub purpose: String,

    /// Data source selection criteria
    pub sources: Sources,

    /// Content extraction specifications
    pub content: Vec<ContentSpec>,

    /// Transformation rules to apply
    pub transforms: Transforms,

    /// Aggregation configuration
    pub aggregate: Aggregate,

    /// Rendering and output specifications
    pub render: Render,
}
