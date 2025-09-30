use dsl_engine::dsl::parser::Parser;

fn main() {
    let parser = Parser::new();
    
    // Parse YAML file
    println!("Parsing YAML file...");
    match parser.parse_file("recipes/h1.yaml") {
        Ok(recipe) => println!("✓ YAML parsed: {}", recipe.id),
        Err(e) => println!("✗ YAML error: {}", e),
    }
    
    // Parse TOML file
    println!("\nParsing TOML file...");
    match parser.parse_file("examples/recipe.toml") {
        Ok(recipe) => println!("✓ TOML parsed: {}", recipe.id),
        Err(e) => println!("✗ TOML error: {}", e),
    }
    
    // Parse JSON file
    println!("\nParsing JSON file...");
    match parser.parse_file("examples/recipe.json") {
        Ok(recipe) => println!("✓ JSON parsed: {}", recipe.id),
        Err(e) => println!("✗ JSON error: {}", e),
    }
    
    // Parse with environment variables
    println!("\nParsing with environment variable overrides...");
    match parser.parse_with_env("examples/recipe.toml", "DSL") {
        Ok(recipe) => println!("✓ Parsed with env: {}", recipe.id),
        Err(e) => println!("✗ Error: {}", e),
    }
    
    // Merge multiple config files
    println!("\nMerging multiple config files...");
    let files = vec!["examples/recipe.toml", "examples/recipe.json"];
    match parser.parse_merged(&files) {
        Ok(recipe) => println!("✓ Merged configs: {}", recipe.id),
        Err(e) => println!("✗ Merge error: {}", e),
    }
}