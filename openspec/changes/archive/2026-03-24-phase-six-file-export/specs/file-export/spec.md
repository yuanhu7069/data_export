## ADDED Requirements

### Requirement: 文件导出配置界面
系统SHALL提供文件导出配置界面，允许用户选择导出格式、设置文件路径和配置导出选项。

#### Scenario: 打开文件导出选项卡
- **WHEN** 用户打开导出配置弹窗
- **AND** 用户点击"文件导出"选项卡
- **THEN** 系统显示文件导出配置界面

#### Scenario: 选择导出格式
- **WHEN** 用户在文件导出配置界面
- **AND** 用户从格式下拉框选择格式（Excel 或 CSV）
- **THEN** 系统显示对应格式的配置选项

#### Scenario: 选择文件保存路径
- **WHEN** 用户点击"选择文件"按钮
- **THEN** 系统弹出文件保存对话框
- **AND** 用户可以选择保存目录和输入文件名
- **AND** 系统记录选择的文件路径

### Requirement: Excel 导出功能
系统SHALL支持将查询结果导出为 Excel (.xlsx) 格式文件。

#### Scenario: 配置 Excel 导出选项
- **WHEN** 用户选择 Excel 格式
- **THEN** 系统显示 Excel 专用选项
- **AND** 用户可以设置 Sheet 名称（默认 "Sheet1"）
- **AND** 用户可以选择是否包含表头（默认包含）

#### Scenario: 执行 Excel 导出
- **WHEN** 用户确认导出配置
- **AND** 用户点击"开始导出"
- **THEN** 系统执行 SQL 查询
- **AND** 系统将查询结果写入 Excel 文件
- **AND** 导出完成后显示成功提示

### Requirement: CSV 导出功能
系统SHALL支持将查询结果导出为 CSV 格式文件。

#### Scenario: 配置 CSV 导出选项
- **WHEN** 用户选择 CSV 格式
- **THEN** 系统显示 CSV 专用选项
- **AND** 用户可以选择分隔符（逗号/分号/制表符）
- **AND** 用户可以选择编码（UTF-8/GBK）
- **AND** 用户可以选择是否包含表头（默认包含）

#### Scenario: 执行 CSV 导出
- **WHEN** 用户确认导出配置
- **AND** 用户点击"开始导出"
- **THEN** 系统执行 SQL 查询
- **AND** 系统将查询结果写入 CSV 文件
- **AND** 对包含特殊字符的字段进行正确转义
- **AND** 导出完成后显示成功提示

### Requirement: 文件冲突处理
系统SHALL提供文件冲突处理策略，当目标文件已存在时按用户选择的策略处理。

#### Scenario: 覆盖已存在的文件
- **WHEN** 用户选择"覆盖"策略
- **AND** 目标文件已存在
- **THEN** 系统直接覆盖原文件

#### Scenario: 自动重命名文件
- **WHEN** 用户选择"重命名"策略（默认）
- **AND** 目标文件已存在
- **THEN** 系统自动在文件名后添加序号（如 data.xlsx → data_1.xlsx）
- **AND** 使用第一个可用的序号

#### Scenario: 跳过导出
- **WHEN** 用户选择"跳过"策略
- **AND** 目标文件已存在
- **THEN** 系统取消导出操作
- **AND** 显示"文件已存在，导出已取消"提示

### Requirement: 文件导出后端API
系统SHALL提供后端API执行文件导出操作，支持异步执行和进度回调。

#### Scenario: 调用文件导出API
- **WHEN** 前端调用 `execute_export_to_file` 命令
- **AND** 提供 SQL、源数据源ID、文件导出配置
- **THEN** 后端执行 SQL 查询
- **AND** 将结果写入指定文件
- **AND** 通过事件通道发送进度更新
- **AND** 导出完成后返回导出结果

#### Scenario: 处理大文件导出
- **WHEN** 导出数据量较大
- **THEN** 后端使用流式写入方式
- **AND** 分批处理数据避免内存溢出
- **AND** 持续发送进度更新

### Requirement: 文件导出结果展示
系统SHALL在文件导出完成后显示导出结果，告知用户成功或失败信息。

#### Scenario: 文件导出成功
- **WHEN** 文件导出操作成功完成
- **THEN** 系统显示"导出成功"提示
- **AND** 显示导出文件路径
- **AND** 显示导出的总行数
- **AND** 显示导出耗时
- **AND** 提供"打开文件所在目录"按钮

#### Scenario: 文件导出失败
- **WHEN** 文件导出操作失败
- **THEN** 系统显示"导出失败"提示
- **AND** 显示具体失败原因
- **AND** 提供重试选项
