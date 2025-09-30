use std::collections::HashMap;
use serde_json::{json, Value};

/// Template definition for expanding simplified recipes
#[derive(Debug, Clone)]
pub struct Template {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub base_recipe: Value,
}

/// Template registry for managing templates
pub struct TemplateRegistry {
    templates: HashMap<String, Template>,
}

impl TemplateRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            templates: HashMap::new(),
        };
        
        // Register built-in templates
        registry.register_builtin_templates();
        registry
    }
    
    /// Get a template by name
    pub fn get_template(&self, name: &str) -> Option<&Template> {
        self.templates.get(name)
    }
    
    /// Register a custom template
    pub fn register_template(&mut self, template: Template) {
        self.templates.insert(template.name.clone(), template);
    }
    
    /// Register built-in templates
    fn register_builtin_templates(&mut self) {
        // Clinic Brief Template
        let clinic_brief = Template {
            id: "clinic_brief_v3".to_string(),
            name: "clinic_brief".to_string(),
            version: "v3".to_string(),
            description: "Clinical brief summary template".to_string(),
            base_recipe: json!({
                "version": "dsl-engine.v0",
                "purpose": "Generate clinical brief summary",
                "sources": {
                    "by_ids": [],
                    "time_range": {}
                },
                "content": [
                    {"type": "meta"},
                    {"type": "vitals"},
                    {"type": "diagnostics"},
                    {"type": "medications"}
                ],
                "transforms": {
                    "privacy_level": "L2",
                    "rules": [
                        "remove_pii",
                        "aggregate_vitals",
                        "summarize_diagnostics"
                    ]
                },
                "aggregate": {
                    "join_on": ["patient_id", "timestamp"],
                    "prefer_recent": true
                },
                "render": {
                    "package_format": "pdf",
                    "template": "clinical_summary_v3",
                    "styles": {
                        "theme": "medical",
                        "font_size": "12pt"
                    }
                }
            }),
        };
        self.register_template(clinic_brief);
        
        // Health Assessment Template
        let health_assessment = Template {
            id: "health_assessment_v1".to_string(),
            name: "health_assessment".to_string(),
            version: "v1".to_string(),
            description: "General health assessment template".to_string(),
            base_recipe: json!({
                "version": "dsl-engine.v0",
                "purpose": "Generate health assessment report",
                "sources": {
                    "by_ids": [],
                    "time_range": {}
                },
                "content": [
                    {"type": "meta"},
                    {"type": "vitals"},
                    {"type": "lifestyle"}
                ],
                "transforms": {
                    "privacy_level": "L2",
                    "rules": [
                        "remove_pii",
                        "calculate_risk_scores"
                    ]
                },
                "aggregate": {
                    "join_on": ["patient_id"],
                    "prefer_recent": true
                },
                "render": {
                    "package_format": "pdf",
                    "template": "health_assessment_v1"
                }
            }),
        };
        self.register_template(health_assessment);
        
        // Research Data Template
        let research_data = Template {
            id: "research_data_v2".to_string(),
            name: "research_data".to_string(),
            version: "v2".to_string(),
            description: "Research data extraction template".to_string(),
            base_recipe: json!({
                "version": "dsl-engine.v0",
                "purpose": "Extract anonymized research data",
                "sources": {
                    "by_ids": [],
                    "by_tags": [],
                    "time_range": {}
                },
                "content": [
                    {"type": "demographics"},
                    {"type": "diagnostics"},
                    {"type": "outcomes"}
                ],
                "transforms": {
                    "privacy_level": "L3",
                    "rules": [
                        "full_anonymization",
                        "statistical_aggregation",
                        "outlier_removal"
                    ]
                },
                "aggregate": {
                    "join_on": ["study_id", "cohort"],
                    "prefer_recent": false,
                    "statistical_methods": ["mean", "median", "std_dev"]
                },
                "render": {
                    "package_format": "json",
                    "template": "research_export_v2"
                }
            }),
        };
        self.register_template(research_data);
    }
}

impl Default for TemplateRegistry {
    fn default() -> Self {
        Self::new()
    }
}