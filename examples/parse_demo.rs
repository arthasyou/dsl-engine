use dsl_engine::dsl::parser::Parser;

fn main() {
    let parser = Parser::new();

    // Parse ultra-simplified YAML file - only 6 fields!
    println!("Parsing ultra-simplified YAML (6 fields only)...");
    match parser.parse_file("examples/simplified.yaml") {
        Ok(recipe) => {
            println!("✓ YAML parsed successfully\n");
            println!("   {:#?}", recipe);
        }
        Err(e) => println!("✗ YAML error: {}", e),
    }
}
