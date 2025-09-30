use std::path::Path;

use config::{Config, File, FileFormat};

use crate::{
    dsl::{ast::Recipe, validate::Validator},
    error::{DslError, ParseError, Result},
};

/// Parser for DSL recipes using the config crate
pub struct Parser {
    validate: bool,
    strict_mode: bool,
}

impl Parser {
    /// Create a new parser with default settings
    pub fn new() -> Self {
        Self {
            validate: true,
            strict_mode: false,
        }
    }

    /// Create a parser that skips validation
    pub fn without_validation() -> Self {
        Self {
            validate: false,
            strict_mode: false,
        }
    }

    /// Enable strict validation mode
    pub fn strict(mut self) -> Self {
        self.strict_mode = true;
        self
    }

    /// Parse from a file path using config crate
    pub fn parse_file<P: AsRef<Path>>(&self, path: P) -> Result<Recipe> {
        let path = path.as_ref();

        // Build config from file - config crate auto-detects format
        let config = Config::builder()
            .add_source(File::from(path))
            .build()
            .map_err(|e| ParseError::ConfigError(e.to_string()))?;

        // Deserialize into Recipe
        let recipe: Recipe = config
            .try_deserialize()
            .map_err(|e| ParseError::ConfigError(e.to_string()))?;

        if self.validate {
            self.validate_recipe(&recipe)?;
        }

        Ok(recipe)
    }

    /// Parse from string with explicit format
    pub fn parse_str(&self, content: &str, format: FileFormat) -> Result<Recipe> {
        // Build config from string with specified format
        let config = Config::builder()
            .add_source(File::from_str(content, format))
            .build()
            .map_err(|e| ParseError::ConfigError(e.to_string()))?;

        // Deserialize into Recipe
        let recipe: Recipe = config
            .try_deserialize()
            .map_err(|e| ParseError::ConfigError(e.to_string()))?;

        if self.validate {
            self.validate_recipe(&recipe)?;
        }

        Ok(recipe)
    }

    /// Parse from YAML string
    pub fn parse_yaml(&self, content: &str) -> Result<Recipe> {
        self.parse_str(content, FileFormat::Yaml)
    }

    /// Parse from JSON string
    pub fn parse_json(&self, content: &str) -> Result<Recipe> {
        self.parse_str(content, FileFormat::Json)
    }

    /// Parse from TOML string
    pub fn parse_toml(&self, content: &str) -> Result<Recipe> {
        self.parse_str(content, FileFormat::Toml)
    }

    /// Parse from INI string
    pub fn parse_ini(&self, content: &str) -> Result<Recipe> {
        self.parse_str(content, FileFormat::Ini)
    }

    /// Parse from RON string
    pub fn parse_ron(&self, content: &str) -> Result<Recipe> {
        self.parse_str(content, FileFormat::Ron)
    }

    /// Parse from JSON5 string
    pub fn parse_json5(&self, content: &str) -> Result<Recipe> {
        self.parse_str(content, FileFormat::Json5)
    }

    /// Parse with environment variable overrides
    pub fn parse_with_env<P: AsRef<Path>>(&self, path: P, env_prefix: &str) -> Result<Recipe> {
        let path = path.as_ref();

        // Build config with file and environment variables
        let config = Config::builder()
            .add_source(File::from(path))
            .add_source(config::Environment::with_prefix(env_prefix))
            .build()
            .map_err(|e| ParseError::ConfigError(e.to_string()))?;

        let recipe: Recipe = config
            .try_deserialize()
            .map_err(|e| ParseError::ConfigError(e.to_string()))?;

        if self.validate {
            self.validate_recipe(&recipe)?;
        }

        Ok(recipe)
    }

    /// Merge multiple configuration files
    pub fn parse_merged<P: AsRef<Path>>(&self, paths: &[P]) -> Result<Recipe> {
        let mut builder = Config::builder();

        // Add all config files - later files override earlier ones
        for path in paths {
            builder = builder.add_source(File::from(path.as_ref()));
        }

        let config = builder
            .build()
            .map_err(|e| ParseError::ConfigError(e.to_string()))?;

        let recipe: Recipe = config
            .try_deserialize()
            .map_err(|e| ParseError::ConfigError(e.to_string()))?;

        if self.validate {
            self.validate_recipe(&recipe)?;
        }

        Ok(recipe)
    }

    /// Validate a parsed recipe
    fn validate_recipe(&self, recipe: &Recipe) -> Result<()> {
        let mut validator = Validator::new();

        if let Err(errors) = validator.validate(recipe) {
            return Err(DslError::Parse(ParseError::ValidationErrors(errors)));
        }

        Ok(())
    }
}

impl Default for Parser {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience function to parse a recipe file with validation
pub fn parse_recipe_file<P: AsRef<Path>>(path: P) -> Result<Recipe> {
    Parser::new().parse_file(path)
}

/// Convenience function to parse YAML string with validation
pub fn parse_recipe_yaml(content: &str) -> Result<Recipe> {
    Parser::new().parse_yaml(content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_valid_yaml() {
        let yaml = r#"
version: "dsl-engine.v0"
id: "test_recipe"
purpose: "Test recipe"
sources:
  by_ids: ["id1"]
content:
  - type: meta
transforms:
  privacy_level: L2
  rules: []
aggregate:
  join_on: ["id"]
  prefer_recent: true
render:
  package_format: pdf
  template: "template1"
"#;

        let result = parse_recipe_yaml(yaml);
        assert!(result.is_ok());

        let recipe = result.unwrap();
        assert_eq!(recipe.id, "test_recipe");
    }

    #[test]
    fn test_parse_invalid_version() {
        let yaml = r#"
version: "invalid"
id: "test"
purpose: "Test"
sources:
  by_ids: ["id1"]
content:
  - type: meta
transforms:
  privacy_level: L2
  rules: []
aggregate:
  join_on: ["id"]
render:
  package_format: pdf
  template: "t1"
"#;

        let result = parse_recipe_yaml(yaml);
        assert!(result.is_err());

        match result.unwrap_err() {
            DslError::Parse(ParseError::ValidationErrors(errors)) => {
                assert!(errors[0].contains("Invalid version"));
            }
            _ => panic!("Expected validation error"),
        }
    }

    #[test]
    fn test_parser_without_validation() {
        let yaml = r#"
version: "invalid"  # This would normally fail validation
id: "test"
purpose: "Test"
sources:
  by_ids: ["id1"]
content:
  - type: meta
transforms:
  privacy_level: L2
  rules: []
aggregate:
  join_on: ["id"]
render:
  package_format: pdf
  template: "t1"
"#;

        let parser = Parser::without_validation();
        let result = parser.parse_yaml(yaml);
        assert!(result.is_ok()); // Should succeed because validation is skipped
    }
}
