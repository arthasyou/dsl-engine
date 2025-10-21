use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Rendering specifications (S5 Render)
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Render {
    /// Output package format
    pub package_format: PackageFormat,

    /// Template to use
    pub template: String,

    /// Charts to include
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charts: Option<Vec<Chart>>,

    /// Watermark configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub watermark: Option<Watermark>,

    /// Signature configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<Signature>,
}

/// Package output formats
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum PackageFormat {
    Pdf,
    Html,
    Json,
    Csv,
}

/// Chart specification
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Chart {
    pub metric: String,

    #[serde(rename = "type")]
    pub chart_type: ChartType,

    pub period_days: u32,
}

/// Chart types
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ChartType {
    Line,
    Bar,
    Scatter,
    Pie,
}

/// Watermark configuration
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Watermark {
    /// Visible watermark with template variables
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visible: Option<String>,

    /// Include invisible watermark
    #[serde(default)]
    pub invisible: bool,
}

/// Signature configuration
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Signature {
    /// Who signs the document
    pub signer: String,

    /// Include manifest in signature
    #[serde(default)]
    pub include_manifest: bool,
}