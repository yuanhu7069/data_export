## MODIFIED Requirements

### Requirement: Excel 导出功能
系统SHALL支持将查询结果导出为 Excel (.xlsx) 格式文件，并应用专业的样式美化。

#### Scenario: 配置 Excel 导出选项
- **WHEN** 用户选择 Excel 格式
- **THEN** 系统显示 Excel 专用选项
- **AND** 用户可以设置 Sheet 名称（默认 "Sheet1"）
- **AND** 用户可以选择是否包含表头（默认包含）
- **AND** 用户可以选择是否应用样式（默认启用）

#### Scenario: 执行带样式的 Excel 导出
- **WHEN** 用户确认导出配置
- **AND** 用户启用样式选项
- **AND** 用户点击"开始导出"
- **THEN** 系统执行 SQL 查询
- **AND** 系统将查询结果写入 Excel 文件
- **AND** 表头应用深蓝色背景 + 白色粗体样式
- **AND** 数据行应用斑马纹效果（交替浅灰/白色）
- **AND** 所有单元格应用细边框
- **AND** 列宽根据内容自动调整
- **AND** 导出完成后显示成功提示

#### Scenario: 执行无样式的 Excel 导出
- **WHEN** 用户禁用样式选项
- **AND** 用户点击"开始导出"
- **THEN** 系统导出纯数据 Excel 文件
- **AND** 不包含任何样式格式
- **AND** 文件大小更小

#### Scenario: 大量数据样式性能
- **WHEN** 导出超过 10000 行的数据
- **AND** 启用样式选项
- **THEN** 样式应用不显著影响导出性能
- **AND** 每 100 行批量写入并发送进度更新

## ADDED Requirements

### Requirement: Excel 样式配置
系统SHALL提供 Excel 样式相关的配置选项。

#### Scenario: 样式开关配置
- **WHEN** 用户在 Excel 导出配置界面
- **THEN** 显示"应用样式"复选框
- **AND** 默认状态为选中（启用样式）
- **AND** 用户可以随时切换

#### Scenario: 样式配置持久化
- **WHEN** 用户修改样式开关状态
- **THEN** 配置随其他文件导出选项一起保存
- **AND** 下次打开弹窗时恢复上次设置
