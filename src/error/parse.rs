use std::io;
use thiserror::Error;

/// Parser errors
#[derive(Debug, Error)]
pub enum ParseError {
    #[error("IO error: {0}")]
    IoError(#[from] io::Error),
    
    #[error("Config error: {0}")]
    ConfigError(String),
    
    #[error("Validation errors: {0:?}")]
    ValidationErrors(Vec<String>),
    
    #[error("Unsupported file extension: {0}")]
    UnsupportedExtension(String),
}
