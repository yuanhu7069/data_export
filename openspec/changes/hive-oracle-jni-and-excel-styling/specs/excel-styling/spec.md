## ADDED Requirements

### Requirement: Excel 表头样式
系统SHALL为 Excel 导出的表头应用专业样式。

#### Scenario: 表头样式应用
- **WHEN** 导出数据到 Excel 文件
- **AND** 配置 include_header 为 true
- **THEN** 表头行使用深蓝色背景 (#4472C4)
- **AND** 表头文字使用白色粗体
- **AND** 表头单元格应用细边框

### Requirement: Excel 数据行样式
系统SHALL为 Excel 数据行应用交替背景色（斑马纹效果）。

#### Scenario: 斑马纹效果
- **WHEN** 导出数据到 Excel 文件
- **AND** 数据行数大于 0
- **THEN** 奇数行使用白色背景
- **AND** 偶数行使用浅灰色背景 (#F2F2F2)
- **AND** 所有数据行应用细边框

#### Scenario: 大量数据行样式
- **WHEN** 导出超过 10000 行的数据
- **THEN** 样式应用不显著影响导出性能
- **AND** 内存占用保持在合理范围

### Requirement: Excel 列宽自适应
系统SHALL根据内容自动调整 Excel 列宽。

#### Scenario: 列宽自动计算
- **WHEN** 导出数据到 Excel 文件
- **THEN** 每列宽度根据该列最长内容计算
- **AND** 计算公式为：字符数 × 1.2 + 2（单位：字符宽度）
- **AND** 最小列宽为 8，最大列宽为 50

#### Scenario: 中文内容列宽
- **WHEN** 列内容包含中文字符
- **THEN** 中文字符按 2 个字符宽度计算
- **AND** 确保中文内容不被截断

### Requirement: Excel 样式配置选项
系统SHALL提供 Excel 样式配置选项。

#### Scenario: 启用/禁用样式
- **WHEN** 用户配置 Excel 导出选项
- **THEN** 提供 "应用样式" 开关选项
- **AND** 默认启用样式

#### Scenario: 仅基础数据导出
- **WHEN** 用户禁用样式选项
- **THEN** 导出无样式的纯数据 Excel
- **AND** 文件大小更小，打开速度更快
