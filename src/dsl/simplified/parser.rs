use std::path::Path;
use config::{Config, File, FileFormat};

use super::ast::SimplifiedRecipe;
use crate::error::{Result, ParseError};

/// Parse a simplified recipe file
pub fn parse_simplified_file<P: AsRef<Path>>(path: P) -> Result<SimplifiedRecipe> {
    let config = Config::builder()
        .add_source(File::from(path.as_ref()))
        .build()
        .map_err(|e| ParseError::ConfigError(e.to_string()))?;
    
    let simplified: SimplifiedRecipe = config
        .try_deserialize()
        .map_err(|e| ParseError::ConfigError(e.to_string()))?;
    
    validate_simplified(&simplified)?;
    Ok(simplified)
}

/// Parse simplified recipe from string
pub fn parse_simplified(content: &str) -> Result<SimplifiedRecipe> {
    parse_simplified_with_format(content, FileFormat::Yaml)
}

/// Parse simplified recipe with specific format
pub fn parse_simplified_with_format(content: &str, format: FileFormat) -> Result<SimplifiedRecipe> {
    let config = Config::builder()
        .add_source(File::from_str(content, format))
        .build()
        .map_err(|e| ParseError::ConfigError(e.to_string()))?;
    
    let simplified: SimplifiedRecipe = config
        .try_deserialize()
        .map_err(|e| ParseError::ConfigError(e.to_string()))?;
    
    validate_simplified(&simplified)?;
    Ok(simplified)
}

/// Validate simplified recipe
fn validate_simplified(recipe: &SimplifiedRecipe) -> Result<()> {
    // Validate mode
    if !recipe.mode.starts_with("recipe_") {
        return Err(ParseError::ValidationErrors(vec![
            format!("Invalid mode: {}. Must start with 'recipe_'", recipe.mode)
        ]).into());
    }
    
    // Validate template
    if recipe.use_template.is_empty() {
        return Err(ParseError::ValidationErrors(vec![
            "Template ('use' field) is required".to_string()
        ]).into());
    }
    
    // Validate privacy level
    let valid_privacy = ["L1", "L2", "L3", "L4"];
    if !valid_privacy.contains(&recipe.privacy.as_str()) {
        return Err(ParseError::ValidationErrors(vec![
            format!("Invalid privacy level: {}. Must be one of: L1, L2, L3, L4", recipe.privacy)
        ]).into());
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parse_simplified() {
        let yaml = r#"
mode: recipe_v0
use: clinic_brief@v3
ids: ["cid:check_2024", "cid:blood_q1"]
from: 1704067200
to: 1751222399
privacy: L2
aggregate: llm
recipient_id: "did:key:zDoctorA"
llm_input: |
  Focus on blood glucose and platelet metrics.
"#;
        
        let result = parse_simplified(yaml);
        assert!(result.is_ok());
        
        let recipe = result.unwrap();
        assert_eq!(recipe.mode, "recipe_v0");
        assert_eq!(recipe.use_template, "clinic_brief@v3");
        assert_eq!(recipe.privacy, "L2");
    }
    
    #[test]
    fn test_minimal_simplified() {
        let yaml = r#"
mode: recipe_v0
use: health_assessment
ids: ["patient_001"]
"#;
        
        let result = parse_simplified(yaml);
        assert!(result.is_ok());
        
        let recipe = result.unwrap();
        assert_eq!(recipe.privacy, "L2"); // Default value
    }
    
    #[test]
    fn test_invalid_mode() {
        let yaml = r#"
mode: invalid
use: clinic_brief
ids: ["test"]
"#;
        
        let result = parse_simplified(yaml);
        assert!(result.is_err());
    }
}