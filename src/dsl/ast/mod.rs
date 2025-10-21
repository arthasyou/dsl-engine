//! AST (Abstract Syntax Tree) module for DSL Engine
//!
//! Simplified structure for recipe_v0 mode.
//! The root entry point is `Recipe` - all DSL documents start from this structure.

mod recipe;

// Main entry point - this is THE root of the AST
pub use recipe::Recipe;
