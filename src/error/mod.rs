//! Error types for the DSL Engine
//! 
//! Each error type is defined in its own module for better organization.

pub mod parse;
pub mod validate;
pub mod execution;

// Re-export error types for convenience
pub use parse::ParseError;
pub use validate::ValidationError;
pub use execution::ExecutionError;

use thiserror::Error;

/// Main error type that encompasses all possible errors in the DSL Engine
#[derive(Debug, Error)]
pub enum DslError {
    #[error("Parse error: {0}")]
    Parse(#[from] ParseError),
    
    #[error("Validation error: {0}")]
    Validation(#[from] ValidationError),
    
    #[error("Execution error: {0}")]
    Execution(#[from] ExecutionError),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Serialization error: {0}")]
    Serialization(String),
}

/// Unified Result type for all DSL operations
pub type Result<T> = std::result::Result<T, DslError>;