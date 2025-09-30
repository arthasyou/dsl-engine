use thiserror::Error;

/// Execution errors that can occur during recipe processing
#[derive(Debug, Error)]
pub enum ExecutionError {
    #[error("Source not found: {0}")]
    SourceNotFound(String),

    #[error("Failed to extract content: {0}")]
    ExtractionFailed(String),

    #[error("Transform operation failed: {0}")]
    TransformFailed(String),

    #[error("Aggregation failed: {0}")]
    AggregationFailed(String),

    #[error("Render failed: {0}")]
    RenderFailed(String),

    #[error("LLM model error: {0}")]
    LlmError(String),

    #[error("Template not found: {0}")]
    TemplateNotFound(String),

    #[error("Timeout occurred after {0} seconds")]
    Timeout(u64),
}
