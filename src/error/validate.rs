use thiserror::Error;

/// Validation errors
#[derive(Debug, Error)]
pub enum ValidationError {
    #[error("Invalid version format: {0}")]
    InvalidVersion(String),

    #[error("Invalid time range: {0}")]
    InvalidTimeRange(String),

    #[error("Invalid privacy level: {0}. Must be one of: L1, L2, L3, L4")]
    InvalidPrivacyLevel(String),

    #[error("Invalid rate value: {0}. Must be between 0.0 and 1.0")]
    InvalidRate(f64),

    #[error("Field validation error: {0}")]
    FieldError(String),

    #[error("Multiple validation errors: {0:?}")]
    Multiple(Vec<String>),
}

impl From<Vec<String>> for ValidationError {
    fn from(errors: Vec<String>) -> Self {
        if errors.len() == 1 {
            ValidationError::FieldError(errors.into_iter().next().unwrap())
        } else {
            ValidationError::Multiple(errors)
        }
    }
}
