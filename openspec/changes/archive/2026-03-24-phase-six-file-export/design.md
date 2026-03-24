## Context

阶段五已完成数据库导出功能，实现了 SQL 查询结果导出到目标数据库的能力。现在需要扩展导出功能，支持将查询结果导出为文件格式（Excel、CSV），满足用户离线查看和分享数据的需求。

## Goals / Non-Goals

**Goals:**
- 实现 Excel (.xlsx) 格式文件导出
- 实现 CSV 格式文件导出
- 提供文件路径选择、文件名配置功能
- 支持文件冲突处理（覆盖/重命名/跳过）
- 复用阶段五的进度回调和结果展示机制

**Non-Goals:**
- 不支持 .xls 格式（仅支持 .xlsx）
- 不支持 Excel 复杂格式（仅基础数据写入）
- 不支持多 Sheet 导出（单 Sheet 模式）
- 不实现文件加密功能

## Decisions

### 1. Rust Excel 库选择
**Decision**: 使用 `rust_xlsxwriter` 库处理 Excel 导出。

**Rationale**:
- `rust_xlsxwriter` 是纯 Rust 实现，无需依赖外部库
- 性能优秀，API 设计简洁
- 支持流式写入，适合大数据量导出

**Alternatives Considered**:
- `calamine`: 主要用于读取，写入功能较弱
- `xlsxwriter`: 需要 C 依赖，增加编译复杂度

### 2. CSV 编码处理
**Decision**: 默认使用 UTF-8 编码，支持 GBK 编码选项。

**Rationale**:
- UTF-8 是现代标准，兼容性好
- GBK 支持满足中文 Excel 用户的传统需求
- 使用 `encoding_rs` 库处理编码转换

### 3. 文件冲突处理策略
**Decision**: 默认采用"重命名"策略（在文件名后添加序号）。

**Rationale**:
- 避免用户误覆盖重要文件
- 符合大多数导出工具的默认行为
- 提供覆盖和跳过选项满足特殊需求

### 4. 前端文件路径选择
**Decision**: 使用 Tauri 的 `save` 对话框 API。

**Rationale**:
- 原生对话框体验好
- 支持文件过滤器（.xlsx, .csv）
- 自动处理跨平台路径差异

### 5. 进度回调复用
**Decision**: 复用阶段五的 `export-progress` 事件机制。

**Rationale**:
- 保持导出体验一致性
- 减少重复代码
- 前端组件可复用 `ExportProgress` 组件

## Risks / Trade-offs

**[Risk] Excel 大文件内存占用** → Mitigation: 使用流式写入，分批处理数据，单文件限制 100 万行

**[Risk] 特殊字符导致 CSV 格式问题** → Mitigation: 对包含分隔符、引号、换行符的字段进行正确转义

**[Trade-off] 功能 vs 复杂度** → 仅实现基础导出，不支持复杂 Excel 格式，保持实现简洁

## Migration Plan

不适用（新增功能，无迁移需求）

## Open Questions

无
