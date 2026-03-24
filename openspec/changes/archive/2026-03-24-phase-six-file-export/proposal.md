## Why

当前应用仅支持将查询结果导出到数据库，用户还需要将数据导出为文件格式（Excel、CSV）以便离线查看、分享或进一步处理。实现文件导出功能可以满足用户多样化的数据导出需求，提升工具的实用性。

## What Changes

- 新增文件导出功能，支持 Excel (.xlsx) 和 CSV 两种格式
- 在导出配置弹窗中添加"文件导出"选项卡，与"数据库导出"并列
- 实现文件路径选择、文件名配置、编码设置等功能
- 实现 Excel 专用选项：Sheet名称、是否包含表头
- 实现 CSV 专用选项：分隔符、编码、是否包含表头
- 实现文件冲突处理策略：覆盖、重命名（默认）、跳过
- 复用数据库导出的进度回调和结果展示机制

## Capabilities

### New Capabilities

- `file-export`: 文件导出功能，支持 Excel 和 CSV 格式导出，包含文件路径选择、格式配置、冲突处理等能力

### Modified Capabilities

- 无（此阶段不修改现有功能的需求规格，仅添加新功能）

## Impact

- **前端组件**: 扩展 `ExportModal.tsx` 的文件导出选项卡，新增 `FileExportTab.tsx`
- **后端 API**: 新增 `execute_export_to_file` Rust 命令
- **状态管理**: 扩展 `exportStore.ts` 添加文件导出配置状态
- **依赖库**: Rust 后端需要添加 Excel 和 CSV 处理库依赖
- **文件系统**: 新增文件选择和保存对话框交互
