use dsl_engine::dsl::simplified::{parse_simplified, expand_to_recipe};
use dsl_engine::dsl::parser::Parser;

fn main() {
    println!("=== Simplified Recipe Demo ===\n");
    
    // Example 1: Parse simplified YAML
    let yaml = r#"
mode: recipe_v0
use: clinic_brief
ids: ["patient_001", "patient_002"]
privacy: L2
aggregate: rule
"#;
    
    println!("1. Parsing simplified YAML:");
    println!("{}", yaml);
    
    match parse_simplified(yaml) {
        Ok(simplified) => {
            println!("✓ Simplified recipe parsed successfully");
            println!("  Template: {}", simplified.use_template);
            println!("  Privacy: {}", simplified.privacy);
            
            // Expand to full recipe
            println!("\n2. Expanding to full Recipe AST:");
            match expand_to_recipe(&simplified) {
                Ok(recipe) => {
                    println!("✓ Expanded to full recipe");
                    println!("  ID: {}", recipe.id);
                    println!("  Version: {}", recipe.version);
                    println!("  Purpose: {}", recipe.purpose);
                    println!("  Content types: {} items", recipe.content.len());
                }
                Err(e) => println!("✗ Expansion error: {}", e),
            }
        }
        Err(e) => println!("✗ Parse error: {}", e),
    }
    
    // Example 2: Parse from file
    println!("\n3. Parsing simplified recipe from file:");
    let parser = Parser::new();
    
    if let Ok(simplified_str) = std::fs::read_to_string("examples/simplified.yaml") {
        match parse_simplified(&simplified_str) {
            Ok(simplified) => {
                println!("✓ Loaded from file: examples/simplified.yaml");
                println!("  Mode: {}", simplified.mode);
                println!("  Template: {}", simplified.use_template);
                
                if let Some(ids) = &simplified.ids {
                    println!("  IDs: {:?}", ids);
                }
                
                // Expand with LLM configuration
                match expand_to_recipe(&simplified) {
                    Ok(recipe) => {
                        println!("\n✓ Expanded with LLM aggregation");
                        
                        // Show aggregation type
                        match &recipe.aggregate {
                            dsl_engine::dsl::ast::Aggregate::RuleBased(_) => {
                                println!("  Aggregation: Rule-based");
                            }
                            dsl_engine::dsl::ast::Aggregate::LlmBased(llm) => {
                                println!("  Aggregation: LLM-based");
                                println!("  Model: {}", llm.model);
                            }
                        }
                    }
                    Err(e) => println!("✗ Expansion error: {}", e),
                }
            }
            Err(e) => println!("✗ Parse error: {}", e),
        }
    } else {
        println!("  File not found: examples/simplified.yaml");
    }
    
    // Example 3: Minimal simplified recipe
    println!("\n4. Minimal simplified recipe:");
    let minimal = r#"
mode: recipe_v0
use: health_assessment
ids: ["test_patient"]
"#;
    
    match parse_simplified(minimal) {
        Ok(simplified) => {
            println!("✓ Minimal recipe parsed");
            println!("  Using defaults:");
            println!("    Privacy: {} (default)", simplified.privacy);
            println!("    Aggregate: {:?} (default)", simplified.aggregate);
        }
        Err(e) => println!("✗ Parse error: {}", e),
    }
}