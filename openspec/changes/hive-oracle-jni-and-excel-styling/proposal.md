## Why

当前 Hive 和 Oracle 数据源的导出功能仅实现了占位符，无法实际执行 SQL 查询。同时，导出的 Excel 文件样式单一，缺乏专业的视觉效果。本次变更是为了完善这两个关键数据库类型的支持，并提升导出文件的用户体验。

## What Changes

1. **实现 Hive JDBC 驱动** - 通过 JNI 桥接 Java Hive JDBC 驱动，实现完整的 SQL 查询执行能力
2. **实现 Oracle JDBC 驱动** - 通过 JNI 桥接 Java Oracle JDBC 驱动，实现完整的 SQL 查询执行能力
3. **美化 Excel 导出样式** - 为 Excel 导出添加表头样式、交替行颜色、列宽自适应、边框等视觉效果

## Capabilities

### New Capabilities
- `hive-jdbc-driver`: Hive 数据库 JDBC 驱动实现，通过 JNI 桥接 Java 驱动
- `oracle-jdbc-driver`: Oracle 数据库 JDBC 驱动实现，通过 JNI 桥接 Java 驱动
- `excel-styling`: Excel 文件样式美化能力，包含表头样式、行样式、列宽调整等

### Modified Capabilities
- `file-export`: 增强 Excel 导出功能，添加样式美化选项

## Impact

- **后端代码**: 
  - `src-tauri/src/database/hive/` - 新增 Hive 驱动完整实现
  - `src-tauri/src/database/oracle/` - 新增 Oracle 驱动完整实现
  - `src-tauri/src/commands/export.rs` - 修改 Excel 导出逻辑，添加样式支持
- **依赖变更**: 
  - 需要确保 `lib/` 目录下的 Hive 和 Oracle JDBC jar 文件可用
  - 添加 `rust_xlsxwriter` 的样式相关功能使用
- **配置影响**: 无破坏性变更，现有配置保持兼容
