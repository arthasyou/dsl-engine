use std::collections::HashSet;

use crate::dsl::ast::{Recipe, Chart, Aggregate, AggregateRuleBased, AggregateLlmBased};

/// AST validator for semantic checks
pub struct Validator {
    errors: Vec<String>,
}

impl Validator {
    pub fn new() -> Self {
        Self { errors: Vec::new() }
    }

    /// Validate a recipe and return any errors found
    pub fn validate(&mut self, recipe: &Recipe) -> Result<(), Vec<String>> {
        self.errors.clear();

        // Validate version format
        self.validate_version(&recipe.version);

        // Validate sources
        self.validate_sources(recipe);

        // Validate transforms
        self.validate_transforms(recipe);

        // Validate aggregation
        self.validate_aggregate(recipe);

        // Validate render configuration
        self.validate_render(recipe);

        if self.errors.is_empty() {
            Ok(())
        } else {
            Err(self.errors.clone())
        }
    }

    fn validate_version(&mut self, version: &str) {
        if !version.starts_with("dsl-engine.") {
            self.errors
                .push(format!("Invalid version format: {}", version));
        }
    }

    fn validate_sources(&mut self, recipe: &Recipe) {
        // Validate time range
        if let Some(time_range) = &recipe.sources.time_range {
            if time_range.from >= time_range.to {
                self.errors
                    .push("Invalid time range: 'from' must be before 'to'".to_string());
            }
        }

        // Validate that at least one source selection method is provided
        if recipe.sources.by_ids.is_none() && recipe.sources.by_tags.is_none() {
            self.errors.push(
                "At least one source selection method (by_ids or by_tags) must be provided"
                    .to_string(),
            );
        }
    }

    fn validate_transforms(&mut self, recipe: &Recipe) {
        // Validate privacy level
        let valid_levels = ["L1", "L2", "L3", "L4"];
        if !valid_levels.contains(&recipe.transforms.privacy_level.as_str()) {
            self.errors.push(format!(
                "Invalid privacy level: {}. Must be one of: L1, L2, L3, L4",
                recipe.transforms.privacy_level
            ));
        }

        // Could add more transform validation here
        // e.g., validate that referenced fields exist
    }

    fn validate_aggregate(&mut self, recipe: &Recipe) {
        match &recipe.aggregate {
            Aggregate::RuleBased(rule_based) => {
                self.validate_rule_based_aggregate(rule_based);
            }
            Aggregate::LlmBased(llm_based) => {
                self.validate_llm_based_aggregate(llm_based);
            }
        }
    }
    
    fn validate_rule_based_aggregate(&mut self, aggregate: &AggregateRuleBased) {
        // Validate drop_missing_rate_gt range
        if let Some(rate) = aggregate.drop_missing_rate_gt {
            if !(0.0 ..= 1.0).contains(&rate) {
                self.errors.push(format!(
                    "drop_missing_rate_gt must be between 0.0 and 1.0, got {}",
                    rate
                ));
            }
        }

        // Validate join_on fields are not empty
        if aggregate.join_on.is_empty() {
            self.errors
                .push("aggregate.join_on must contain at least one field".to_string());
        }
    }
    
    fn validate_llm_based_aggregate(&mut self, aggregate: &AggregateLlmBased) {
        // Validate model is not empty
        if aggregate.model.is_empty() {
            self.errors
                .push("aggregate.model must not be empty for LLM-based aggregation".to_string());
        }
        
        // Could add more validation for LLM parameters here
    }

    fn validate_render(&mut self, recipe: &Recipe) {
        // Validate template is not empty
        if recipe.render.template.is_empty() {
            self.errors
                .push("render.template must not be empty".to_string());
        }

        // Validate charts
        if let Some(charts) = &recipe.render.charts {
            self.validate_charts(charts);
        }

        // Validate watermark template variables (basic check)
        if let Some(watermark) = &recipe.render.watermark {
            if let Some(visible) = &watermark.visible {
                if visible.contains("{{") && !visible.contains("}}") {
                    self.errors
                        .push("Invalid template variable in watermark".to_string());
                }
            }
        }
    }

    fn validate_charts(&mut self, charts: &[Chart]) {
        let mut seen_metrics = HashSet::new();

        for chart in charts {
            // Validate period_days
            if chart.period_days == 0 {
                self.errors.push(format!(
                    "Chart '{}' has invalid period_days: 0",
                    chart.metric
                ));
            }

            // Check for duplicate charts
            if !seen_metrics.insert(&chart.metric) {
                self.errors
                    .push(format!("Duplicate chart for metric: {}", chart.metric));
            }
        }
    }
}

/// Builder for creating validators with custom rules
pub struct ValidatorBuilder {
    strict_mode: bool,
    custom_rules: Vec<Box<dyn Fn(&Recipe) -> Vec<String>>>,
}

impl ValidatorBuilder {
    pub fn new() -> Self {
        Self {
            strict_mode: false,
            custom_rules: Vec::new(),
        }
    }

    pub fn strict_mode(mut self, enabled: bool) -> Self {
        self.strict_mode = enabled;
        self
    }

    pub fn add_custom_rule<F>(mut self, rule: F) -> Self
    where
        F: Fn(&Recipe) -> Vec<String> + 'static,
    {
        self.custom_rules.push(Box::new(rule));
        self
    }

    pub fn build(self) -> ExtendedValidator {
        ExtendedValidator {
            base: Validator::new(),
            strict_mode: self.strict_mode,
            custom_rules: self.custom_rules,
        }
    }
}

/// Extended validator with custom rules
pub struct ExtendedValidator {
    base: Validator,
    strict_mode: bool,
    custom_rules: Vec<Box<dyn Fn(&Recipe) -> Vec<String>>>,
}

impl ExtendedValidator {
    pub fn validate(&mut self, recipe: &Recipe) -> Result<(), Vec<String>> {
        let mut all_errors = Vec::new();

        // Run base validation
        if let Err(errors) = self.base.validate(recipe) {
            all_errors.extend(errors);
        }

        // Run custom rules
        for rule in &self.custom_rules {
            all_errors.extend(rule(recipe));
        }

        // Apply strict mode checks if enabled
        if self.strict_mode {
            all_errors.extend(self.strict_validation(recipe));
        }

        if all_errors.is_empty() {
            Ok(())
        } else {
            Err(all_errors)
        }
    }

    fn strict_validation(&self, recipe: &Recipe) -> Vec<String> {
        let mut errors = Vec::new();

        // In strict mode, require all optional fields
        if recipe.sources.time_range.is_none() {
            errors.push("Strict mode: time_range must be specified".to_string());
        }

        if recipe.render.charts.is_none() {
            errors.push("Strict mode: charts must be specified".to_string());
        }

        if recipe.render.watermark.is_none() {
            errors.push("Strict mode: watermark must be specified".to_string());
        }

        errors
    }
}
