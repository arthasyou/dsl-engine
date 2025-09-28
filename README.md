# DSL Engine

A flexible and extensible DSL execution engine for structured data delivery pipelines.

## Overview

This engine provides a six-stage pipeline for processing and delivering data:

1. **Select**: Choose data sources
2. **Extract**: Pull data from sources
3. **Transform**: Apply transformations
4. **Aggregate**: Combine and summarize
5. **Render**: Format for presentation
6. **Deliver**: Sign, watermark, and send

## Features

- YAML/JSON configuration support
- Dry-run mode for testing
- Pluggable components via traits
- Built-in implementations for common use cases
- Comprehensive error handling
- Audit logging support

## Usage

See `examples/` directory for usage examples.

## License

MIT OR Apache-2.0