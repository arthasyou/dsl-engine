# 极简配置指南

## 最小化配置示例

只需 **6个字段** 即可创建一个完整的recipe配置！

```yaml
# examples/simplified.yaml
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

## 字段说明

### 必填字段 (6个)

| 字段 | 类型 | 说明 | 示例 |
|------|------|------|------|
| `ids` | 数组 | 数据源ID列表 | `["cid:check_2024"]` |
| `from` | 整数 | 起始时间戳 (Unix) | `1704067200` |
| `to` | 整数 | 结束时间戳 (Unix) | `1751222399` |
| `privacy` | 字符串 | 隐私级别 | `L1`, `L2`, `L3`, `L4` |
| `aggregate` | 字符串 | 聚合模式 | `llm`, `rule` |
| `llm_input` | 字符串 | LLM提示词（使用llm模式时） | 多行文本 |

### 可选字段 (3个)

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `mode` | 字符串 | `"recipe_v0"` | Recipe模式版本 |
| `use` | 字符串 | `None` | 模板引用 (如 `clinic_brief@v3`) |
| `recipient_id` | 字符串 | `None` | 接收者DID (可在交付时设置) |

## 完整配置示例

如果需要，也可以包含所有可选字段：

```yaml
mode: recipe_v0
use: clinic_brief@v3
ids:
  - "cid:check_2024"
  - "cid:blood_q1"
from: 1704067200
to: 1751222399
privacy: L2
aggregate: llm
recipient_id: "did:key:zDoctorA"
llm_input: |
  Focus on blood glucose and platelet metrics.
  Highlight any abnormal values or trends.
```

## 使用方式

### Rust代码
```rust
use dsl_engine::dsl::parser::Parser;

fn main() {
    let parser = Parser::new();

    match parser.parse_file("examples/simplified.yaml") {
        Ok(recipe) => {
            println!("Mode: {}", recipe.mode);  // 自动填充为 "recipe_v0"
            println!("IDs: {:?}", recipe.ids);
            // ... 处理recipe
        }
        Err(e) => eprintln!("Error: {}", e),
    }
}
```

### 命令行
```bash
cargo run --example parse_demo
```

输出：
```
✓ YAML parsed successfully
  Mode: recipe_v0 (default)
  IDs: ["cid:check_2024", "cid:blood_q1"]
  From: 1704067200 → To: 1751222399
  Privacy: L2
  Aggregate: llm
  LLM Input: Focus on blood glucose and platelet metrics.
```

## 验证规则

### 时间范围
- `from` 必须小于 `to`

### 隐私级别
- 仅接受: `L1`, `L2`, `L3`, `L4`

### 聚合模式
- `llm`: 使用大语言模型聚合（需要 `llm_input`）
- `rule`: 使用规则聚合（确定性）

### IDs
- 至少包含一个ID
- ID格式: `"cid:xxx"` 或其他有效标识符

## 对比：新旧结构

### ❌ 旧结构 (复杂)
```yaml
version: "dsl-engine.v0"
id: "example_001"
purpose: "Generate report"
sources:
  by_ids: ["source1"]
  time_range:
    from: 1704067200
    to: 1751222399
content:
  - type: meta
  - type: metrics
    names: ["wbc", "platelet"]
transforms:
  privacy_level: L2
  rules: []
aggregate:
  join_on: ["id"]
  prefer_recent: true
render:
  package_format: pdf
  template: "default"
```

### ✅ 新结构 (简洁)
```yaml
ids: ["source1"]
from: 1704067200
to: 1751222399
privacy: L2
aggregate: llm
llm_input: "Analyze metrics"
```

**减少了 85% 的配置行数！**

## 设计理念

1. **必需即必填**: 只要求真正必需的字段
2. **智能默认**: 自动填充合理的默认值
3. **延迟决策**: 某些信息可以在执行时确定（如recipient_id）
4. **模板驱动**: 复杂逻辑通过模板系统处理，而非配置
5. **LLM增强**: 使用自然语言描述需求，而非复杂的规则配置

## FAQ

**Q: 为什么 `mode` 可以省略？**
A: 目前只有一个版本 `recipe_v0`，未来有新版本时再显式指定。

**Q: `use_template` 什么时候需要？**
A: 当需要使用特定模板时。如果不指定，系统可以根据上下文推断或使用默认模板。

**Q: `recipient_id` 为什么是可选的？**
A: 配置定义的是"what to do"（做什么），而recipient可能在运行时才确定（who to send）。

**Q: 如何从旧格式迁移？**
A: 提取必需的6个字段即可。复杂的提取、转换、渲染逻辑由模板系统和引擎处理。
