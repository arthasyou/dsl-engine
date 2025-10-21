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

        doc.push_str("## Mode\n");
        doc.push_str("- **Type**: String\n");
        doc.push_str("- **Pattern**: `recipe_v0`\n");
        doc.push_str("- **Required**: Yes\n\n");

        doc.push_str("## Template (use)\n");
        doc.push_str("- **Type**: String\n");
        doc.push_str("- **Description**: Template reference (e.g., clinic_brief@v3)\n");
        doc.push_str("- **Required**: Yes\n\n");

        doc.push_str("## S1: Select (IDs)\n");
        doc.push_str("- **Type**: Array of strings\n");
        doc.push_str("- **Description**: Source IDs to fetch data from\n");
        doc.push_str("- **Required**: Yes\n\n");

        doc.push_str("## S2: Extract (Time Range)\n");
        doc.push_str("- **from**: Unix timestamp (start)\n");
        doc.push_str("- **to**: Unix timestamp (end)\n");
        doc.push_str("- **Required**: Yes\n\n");

        doc.push_str("## S3: Transform (Privacy)\n");
        doc.push_str("- **Type**: String\n");
        doc.push_str("- **Values**: L1, L2, L3, L4\n");
        doc.push_str("- **Required**: Yes\n\n");

        doc.push_str("## S4: Aggregate\n");
        doc.push_str("- **Type**: String\n");
        doc.push_str("- **Values**: llm, rule\n");
        doc.push_str("- **Required**: Yes\n\n");

        doc.push_str("## S5: Render (Recipient)\n");
        doc.push_str("- **Type**: String\n");
        doc.push_str("- **Description**: Recipient identifier (DID)\n");
        doc.push_str("- **Required**: Yes\n\n");

        doc.push_str("## LLM Input\n");
        doc.push_str("- **Type**: String (optional)\n");
        doc.push_str("- **Description**: Prompt for LLM-based aggregation\n");

        doc
    }

    /// Generate example recipes in different formats
    pub fn generate_example() -> Value {
        json!({
            "ids": [
                "cid:check_2024",
                "cid:blood_q1"
            ],
            "from": 1704067200,  // 2024-01-01
            "to": 1751222399,    // 2025-06-30
            "privacy": "L2",
            "aggregate": "llm",
            "llm_input": "Focus on blood glucose and platelet metrics.\nHighlight any abnormal values or trends."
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
        "ids": [],
        "from": 0,
        "to": 0,
        "privacy": "L1",
        "aggregate": "rule"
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
