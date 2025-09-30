# Supported Configuration Formats

The DSL engine now uses the `config` crate which provides support for multiple configuration formats out of the box.

## Supported Formats

- **YAML** (.yaml, .yml) - Human-readable, indentation-based
- **TOML** (.toml) - Simple, readable, ideal for configuration
- **JSON** (.json) - Machine-readable, widely supported
- **JSON5** (.json5) - JSON with comments and trailing commas
- **INI** (.ini) - Simple key-value pairs with sections
- **RON** (.ron) - Rust Object Notation, Rust-native format

## Features

### Automatic Format Detection
The parser automatically detects the format based on file extension:
```rust
let parser = Parser::new();
let recipe = parser.parse_file("config.toml")?; // Auto-detects TOML
```

### Explicit Format Specification
You can also specify the format explicitly:
```rust
parser.parse_toml(toml_content)?;
parser.parse_json(json_content)?;
parser.parse_yaml(yaml_content)?;
```

### Environment Variable Override
Override configuration values with environment variables:
```rust
// DSL_VERSION=new-version cargo run
parser.parse_with_env("config.toml", "DSL")?;
```

### Configuration Merging
Merge multiple configuration files (later files override earlier ones):
```rust
let files = vec!["base.toml", "override.json"];
parser.parse_merged(&files)?;
```

## Examples

See the `examples/` directory for sample configuration files in different formats:
- `recipe.toml` - TOML format example
- `recipe.json` - JSON format example
- `parse_demo.rs` - Demonstration of parser capabilities

## Migration from serde_yaml

We migrated from directly using `serde_yaml` to using the `config` crate which provides:
- Support for multiple formats without custom code
- Built-in environment variable override support
- Configuration merging capabilities
- Better error messages
- Format auto-detection

The `config` crate internally uses the same parsing libraries (serde_yaml, toml, serde_json) but provides a unified interface.