# AST Simplification Summary

## Overview
The AST structure has been significantly simplified to match the `recipe_v0` mode format used in `examples/simplified.yaml`.

## Changes Made

### 1. Simplified Recipe Structure
**Before** (Complex nested structure):
- `version`, `id`, `purpose`: metadata fields
- `sources`: nested `Sources` struct with `by_ids`, `by_tags`, `time_range`, `dedupe`
- `content`: array of `ContentSpec` enums (Meta, Metrics, Timeseries)
- `transforms`: `Transforms` struct with `privacy_level` and transformation rules
- `aggregate`: `Aggregate` enum (RuleBased, LlmBased) with complex configs
- `render`: `Render` struct with charts, watermark, signature, etc.

**After** (Flat, simple structure):
```rust
pub struct Recipe {
    pub mode: String,              // e.g., "recipe_v0"
    pub use_template: String,      // e.g., "clinic_brief@v3"
    pub ids: Vec<String>,          // Source IDs
    pub from: i64,                 // Start timestamp
    pub to: i64,                   // End timestamp
    pub privacy: String,           // e.g., "L2"
    pub aggregate: String,         // e.g., "llm" or "rule"
    pub recipient_id: String,      // DID
    pub llm_input: Option<String>, // Optional LLM prompt
}
```

### 2. Removed Complex Modules
The following AST modules are no longer exported (kept in `ast_old/` for reference):
- `aggregate.rs` - Complex aggregation types
- `content.rs` - Content extraction specs
- `render.rs` - Rendering configurations
- `source.rs` - Source selection criteria
- `transform.rs` - Transformation rules

### 3. Updated Validator
Simplified validation to match new structure:
- Mode validation (must be "recipe_v0")
- Time range validation (`from < to`)
- Privacy level validation (L1-L4)
- Aggregate mode validation ("llm" or "rule")
- Required fields validation

### 4. Updated Schema Generator
- Simplified documentation generation
- Updated example generation to match new format
- Minimal template now uses flat structure

### 5. Updated Tests
- Parser tests updated for new structure
- Schema tests updated for new format
- All tests passing ✓

## Example YAML Format (Minimal)
```yaml
# Simplified recipe example - only 6 required fields!
ids:
  - "cid:check_2024"
  - "cid:blood_q1"
from: 1704067200  # 2024-01-01
to: 1751222399    # 2025-06-30
privacy: L2
aggregate: llm
llm_input: |
  Focus on blood glucose and platelet metrics.
  Highlight any abnormal values or trends.
```

### Optional Fields
```yaml
# You can optionally specify:
mode: recipe_v0           # Defaults to "recipe_v0"
use: clinic_brief@v3      # Template reference (can be inferred)
recipient_id: "did:key:zDoctorA"  # Can be set at delivery time
```

## Benefits
1. **极简配置**: 只需6个必填字段，3个可选字段
2. **清晰直观**: 字段名直接对应YAML键，无嵌套
3. **易于维护**: 代码量大幅减少，结构扁平
4. **性能优化**: 反序列化开销更小
5. **灵活扩展**: 通过模板系统而非AST处理复杂性
6. **智能默认**: mode自动默认为"recipe_v0"

## Migration Notes
- Old complex recipes need conversion to new format
- Template system handles domain-specific complexity
- LLM-based aggregation provides flexibility without AST complexity
- Old AST preserved in `src/dsl/ast_old/` directory

## Validation Rules

### Required Fields (6个)
- **ids**: 不能为空
- **from**: 起始时间戳
- **to**: 结束时间戳（必须大于from）
- **privacy**: 必须是 L1, L2, L3, 或 L4
- **aggregate**: 必须是 "llm" 或 "rule"
- **llm_input**: LLM聚合时的提示词（可选）

### Optional Fields (3个)
- **mode**: 默认为 "recipe_v0"
- **use_template**: 模板引用（可选，可从上下文推断）
- **recipient_id**: 接收者ID（可选，可在交付时设置）

## Next Steps
The simplified AST is now ready for:
- Template system implementation
- Engine stage implementations (select, extract, transform, aggregate, render)
- LLM integration for flexible aggregation
- Rule-based aggregation for deterministic workflows
