//! AST (Abstract Syntax Tree) module for DSL Engine
//!
//! The root entry point is `Recipe` - all DSL documents start from this structure.

mod aggregate;
mod content;
mod recipe;
mod render;
mod source;
mod transform;

// Main entry point - this is THE root of the AST
pub use recipe::Recipe;
// Export types needed by validators or for pattern matching
pub use aggregate::{Aggregate, AggregateRuleBased, AggregateLlmBased};
pub use render::Chart; // Needed by validator
