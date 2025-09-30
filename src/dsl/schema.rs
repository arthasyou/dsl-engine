use schemars::schema_for;
use serde_json::{Value, json};

use crate::dsl::ast::Recipe;

/// Schema generator for DSL recipes
pub struct SchemaGenerator;

impl SchemaGenerator {
    /// Generate JSON Schema for the Recipe structure
    pub fn generate_json_schema() -> Value {
        let schema = schema_for!(Recipe);
        serde_json::to_value(schema).unwrap()
    }

    /// Generate JSON Schema as a pretty-printed string
    pub fn generate_json_schema_string() -> String {
        let schema = Self::generate_json_schema();
        serde_json::to_string_pretty(&schema).unwrap()
    }

    /// Generate a simplified schema documentation
    pub fn generate_documentation() -> String {
        let mut doc = String::new();

        doc.push_str("# DSL Recipe Schema\n\n");
        doc.push_str("## Version\n");
        doc.push_str("- **Type**: String\n");
        doc.push_str("- **Pattern**: `dsl-engine.v*`\n");
        doc.push_str("- **Required**: Yes\n\n");

        doc.push_str("## ID\n");
        doc.push_str("- **Type**: String\n");
        doc.push_str("- **Description**: Unique identifier for the recipe\n");
        doc.push_str("- **Required**: Yes\n\n");

        doc.push_str("## Purpose\n");
        doc.push_str("- **Type**: String\n");
        doc.push_str("- **Description**: Human-readable description of the recipe's purpose\n");
        doc.push_str("- **Required**: Yes\n\n");

        doc.push_str("## Sources (S1: Select)\n");
        doc.push_str("- **by_ids**: Array of source IDs (optional)\n");
        doc.push_str("- **by_tags**: Array of tags (optional)\n");
        doc.push_str("- **time_range**: Time range with `from` and `to` timestamps (optional)\n");
        doc.push_str(
            "- **dedupe**: Deduplication strategy: `payload_hash`, `content_hash`, or `by_id` \
             (optional)\n\n",
        );

        doc.push_str("## Content (S2: Extract)\n");
        doc.push_str("Array of content specifications:\n");
        doc.push_str("- **meta**: Extract metadata\n");
        doc.push_str("- **metrics**: Extract specific metrics by name (with optional scope)\n");
        doc.push_str("- **timeseries**: Extract time series data for a metric (with optional scope)\n\n");

        doc.push_str("## Transforms (S3: Transform)\n");
        doc.push_str("- **privacy_level**: L1, L2, L3, or L4\n");
        doc.push_str("- **rules**: Array of transformation rules\n");
        doc.push_str("  - **mask**: Fields to mask\n");
        doc.push_str("  - **round**: Rounding configuration\n");
        doc.push_str("  - **unit_convert**: Unit conversion mappings\n");
        doc.push_str("  - **normality**: Normality check with reference range\n\n");

        doc.push_str("## Aggregate (S4: Aggregate)\n");
        doc.push_str("- **join_on**: Fields to join on (required)\n");
        doc.push_str("- **prefer_recent**: Prefer recent data (default: false)\n");
        doc.push_str(
            "- **drop_missing_rate_gt**: Drop columns with missing rate above threshold \
             (optional)\n\n",
        );

        doc.push_str("## Render (S5: Render)\n");
        doc.push_str("- **package_format**: Output format: `pdf`, `html`, `json`, or `csv`\n");
        doc.push_str("- **template**: Template name to use\n");
        doc.push_str("- **charts**: Array of chart configurations (optional)\n");
        doc.push_str("- **watermark**: Watermark configuration (optional)\n");
        doc.push_str("- **signature**: Signature configuration (optional)\n");

        doc
    }

    /// Generate example recipes in different formats
    pub fn generate_example() -> Value {
        json!({
            "version": "dsl-engine.v0",
            "id": "example_recipe_001",
            "purpose": "Generate health assessment report",
            "sources": {
                "by_ids": ["source1", "source2"],
                "by_tags": ["health", "lab"],
                "time_range": {
                    "from": 1704067200,  // 2024-01-01
                    "to": 1719792000      // 2024-07-01
                },
                "dedupe": "payload_hash"
            },
            "content": [
                {"type": "meta"},
                {
                    "type": "metrics",
                    "names": ["wbc", "platelet", "bmi"]
                },
                {
                    "type": "timeseries",
                    "metric": "blood_glucose",
                    "since_days": 365
                }
            ],
            "transforms": {
                "privacy_level": "L2",
                "rules": [
                    {"mask": ["patient.name", "patient.ssn"]},
                    {"round": {"amount": 2}},
                    {"unit_convert": {"glucose": "mg/dL->mmol/L"}},
                    {
                        "normality": {
                            "metric": "platelet",
                            "ref_range": [150.0, 400.0]
                        }
                    }
                ]
            },
            "aggregate": {
                "join_on": ["subject_id", "date"],
                "prefer_recent": true,
                "drop_missing_rate_gt": 0.5
            },
            "render": {
                "package_format": "pdf",
                "template": "clinical_report_v3",
                "charts": [
                    {
                        "metric": "blood_glucose",
                        "type": "line",
                        "period_days": 365
                    },
                    {
                        "metric": "platelet",
                        "type": "bar",
                        "period_days": 180
                    }
                ],
                "watermark": {
                    "visible": "Confidential - For {{recipient}} Only",
                    "invisible": true
                },
                "signature": {
                    "signer": "system",
                    "include_manifest": true
                }
            }
        })
    }

    /// Validate a JSON value against the Recipe schema
    pub fn validate_json(value: &Value) -> Result<Recipe, String> {
        serde_json::from_value::<Recipe>(value.clone())
            .map_err(|e| format!("Schema validation failed: {}", e))
    }
}

/// Generate minimal recipe template
pub fn generate_minimal_template() -> Value {
    json!({
        "version": "dsl-engine.v0",
        "id": "",
        "purpose": "",
        "sources": {
            "by_ids": []
        },
        "content": [
            {"type": "meta"}
        ],
        "transforms": {
            "privacy_level": "L1",
            "rules": []
        },
        "aggregate": {
            "join_on": ["id"],
            "prefer_recent": false
        },
        "render": {
            "package_format": "json",
            "template": "default"
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_json_schema() {
        let schema = SchemaGenerator::generate_json_schema();
        assert!(schema.is_object());
        assert!(schema.get("$schema").is_some());
        assert!(schema.get("title").is_some());
    }

    #[test]
    fn test_validate_example() {
        let example = SchemaGenerator::generate_example();
        let result = SchemaGenerator::validate_json(&example);
        if let Err(e) = &result {
            println!("Validation error: {}", e);
        }
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_minimal_template() {
        let template = generate_minimal_template();
        let result = SchemaGenerator::validate_json(&template);
        assert!(result.is_ok());
    }

    #[test]
    fn test_generate_documentation() {
        let doc = SchemaGenerator::generate_documentation();
        assert!(doc.contains("DSL Recipe Schema"));
        assert!(doc.contains("S1: Select"));
        assert!(doc.contains("S2: Extract"));
        assert!(doc.contains("S3: Transform"));
        assert!(doc.contains("S4: Aggregate"));
        assert!(doc.contains("S5: Render"));
    }
}
