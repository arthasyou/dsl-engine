use crate::dsl::ast::Recipe;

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

        // Validate IDs not empty
        if recipe.ids.is_empty() {
            self.errors.push("IDs list cannot be empty".to_string());
        }

        // Validate time range
        self.validate_time_range(recipe);

        // Validate privacy level
        self.validate_privacy(&recipe.privacy);

        // Validate aggregate mode
        self.validate_aggregate(&recipe.aggregate);

        if self.errors.is_empty() {
            Ok(())
        } else {
            Err(self.errors.clone())
        }
    }

    fn validate_time_range(&mut self, recipe: &Recipe) {
        if recipe.from >= recipe.to {
            self.errors
                .push("Invalid time range: 'from' must be before 'to'".to_string());
        }
    }

    fn validate_privacy(&mut self, privacy: &str) {
        let valid_levels = ["L1", "L2", "L3", "L4"];
        if !valid_levels.contains(&privacy) {
            self.errors.push(format!(
                "Invalid privacy level: {}. Must be one of: L1, L2, L3, L4",
                privacy
            ));
        }
    }

    fn validate_aggregate(&mut self, aggregate: &str) {
        let valid_modes = ["llm", "rule"];
        if !valid_modes.contains(&aggregate) {
            self.errors.push(format!(
                "Invalid aggregate mode: {}. Must be one of: llm, rule",
                aggregate
            ));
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

        // In strict mode, require llm_input when using LLM aggregation
        if recipe.aggregate == "llm" && recipe.llm_input.is_none() {
            errors.push("Strict mode: llm_input must be specified for LLM aggregation".to_string());
        }

        // In strict mode, ensure at least one ID
        if recipe.ids.is_empty() {
            errors.push("Strict mode: at least one ID must be provided".to_string());
        }

        errors
    }
}
