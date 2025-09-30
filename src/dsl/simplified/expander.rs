use serde_json::{json, Value};
use time::OffsetDateTime;

use super::ast::{SimplifiedRecipe, TemplateRef, AggregateStrategy};
use super::templates::TemplateRegistry;
use crate::dsl::ast::Recipe;
use crate::error::{Result, DslError};

/// Expands a simplified recipe to a full Recipe structure
pub struct RecipeExpander {
    registry: TemplateRegistry,
    llm_model: String,
}

impl RecipeExpander {
    pub fn new() -> Self {
        Self {
            registry: TemplateRegistry::new(),
            llm_model: "gpt-4o".to_string(),
        }
    }
    
    pub fn with_llm_model(mut self, model: &str) -> Self {
        self.llm_model = model.to_string();
        self
    }
    
    /// Expand simplified recipe to full recipe
    pub fn expand(&self, simplified: &SimplifiedRecipe) -> Result<Recipe> {
        // Parse template reference
        let template_ref = TemplateRef::parse(&simplified.use_template);
        
        // Get base template
        let template = self.registry
            .get_template(&template_ref.name)
            .ok_or_else(|| DslError::Serialization(
                format!("Template not found: {}", template_ref.name)
            ))?;
        
        // Clone base recipe from template
        let mut recipe_json = template.base_recipe.clone();
        
        // Apply simplified parameters
        self.apply_sources(&mut recipe_json, simplified)?;
        self.apply_privacy(&mut recipe_json, simplified)?;
        self.apply_aggregate(&mut recipe_json, simplified)?;
        self.apply_watermark(&mut recipe_json, simplified)?;
        
        // Generate unique ID
        let timestamp = OffsetDateTime::now_utc().unix_timestamp();
        let id = format!("{}_{}", template.id, timestamp);
        recipe_json["id"] = json!(id);
        
        // Convert to Recipe struct
        let recipe: Recipe = serde_json::from_value(recipe_json)
            .map_err(|e| DslError::Serialization(e.to_string()))?;
        
        Ok(recipe)
    }
    
    fn apply_sources(&self, recipe: &mut Value, simplified: &SimplifiedRecipe) -> Result<()> {
        if let Some(sources) = recipe.get_mut("sources").and_then(|s| s.as_object_mut()) {
            // Apply IDs
            if let Some(ids) = &simplified.ids {
                sources.insert("by_ids".to_string(), json!(ids));
            }
            
            // Apply tags
            if let Some(tags) = &simplified.tags {
                sources.insert("by_tags".to_string(), json!(tags));
            }
            
            // Apply time range
            if simplified.from.is_some() || simplified.to.is_some() {
                let mut time_range = serde_json::Map::new();
                if let Some(from) = simplified.from {
                    time_range.insert("from".to_string(), json!(from));
                }
                if let Some(to) = simplified.to {
                    time_range.insert("to".to_string(), json!(to));
                }
                sources.insert("time_range".to_string(), json!(time_range));
            }
        }
        Ok(())
    }
    
    fn apply_privacy(&self, recipe: &mut Value, simplified: &SimplifiedRecipe) -> Result<()> {
        if let Some(transforms) = recipe.get_mut("transforms").and_then(|t| t.as_object_mut()) {
            transforms.insert("privacy_level".to_string(), json!(simplified.privacy));
        }
        Ok(())
    }
    
    fn apply_aggregate(&self, recipe: &mut Value, simplified: &SimplifiedRecipe) -> Result<()> {
        match simplified.aggregate {
            AggregateStrategy::Llm => {
                // Replace with LLM-based aggregation
                let llm_aggregate = json!({
                    "model": self.llm_model,
                    "output_format": "json",
                    "prompt_template": simplified.llm_input.as_deref().unwrap_or(
                        "Please aggregate the data intelligently, focusing on the most relevant information."
                    )
                });
                recipe["aggregate"] = llm_aggregate;
            }
            AggregateStrategy::Rule => {
                // Keep existing rule-based aggregation or use default
                if recipe.get("aggregate").is_none() {
                    recipe["aggregate"] = json!({
                        "join_on": ["id"],
                        "prefer_recent": true
                    });
                }
            }
        }
        Ok(())
    }
    
    fn apply_watermark(&self, recipe: &mut Value, simplified: &SimplifiedRecipe) -> Result<()> {
        if let Some(recipient_id) = &simplified.recipient_id {
            if let Some(render) = recipe.get_mut("render").and_then(|r| r.as_object_mut()) {
                let now = OffsetDateTime::now_utc();
                let date_str = format!("{:04}-{:02}-{:02}", 
                    now.year(), now.month() as u8, now.day());
                let watermark = json!({
                    "visible": format!("For {} · Generated {}", 
                        recipient_id, date_str
                    ),
                    "invisible": true
                });
                render.insert("watermark".to_string(), watermark);
            }
        }
        Ok(())
    }
}

/// Convenience function to expand a simplified recipe
pub fn expand_to_recipe(simplified: &SimplifiedRecipe) -> Result<Recipe> {
    let expander = RecipeExpander::new();
    expander.expand(simplified)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsl::simplified::parser::parse_simplified;
    
    #[test]
    fn test_expand_simplified() {
        let yaml = r#"
mode: recipe_v0
use: clinic_brief
ids: ["patient_001", "patient_002"]
privacy: L2
aggregate: rule
"#;
        
        let simplified = parse_simplified(yaml).unwrap();
        let result = expand_to_recipe(&simplified);
        assert!(result.is_ok());
        
        let recipe = result.unwrap();
        assert!(recipe.id.starts_with("clinic_brief"));
        assert_eq!(recipe.version, "dsl-engine.v0");
    }
    
    #[test]
    fn test_expand_with_llm() {
        let yaml = r#"
mode: recipe_v0
use: health_assessment
ids: ["patient_001"]
aggregate: llm
llm_input: "Focus on cardiovascular health indicators"
"#;
        
        let simplified = parse_simplified(yaml).unwrap();
        let result = expand_to_recipe(&simplified);
        assert!(result.is_ok());
        
        let recipe = result.unwrap();
        // Check that it's using LLM aggregation
        if let crate::dsl::ast::Aggregate::LlmBased(llm) = &recipe.aggregate {
            assert_eq!(llm.model, "gpt-4o");
        } else {
            panic!("Expected LLM-based aggregation");
        }
    }
}