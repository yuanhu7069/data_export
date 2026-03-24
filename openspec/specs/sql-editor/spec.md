## ADDED Requirements

### Requirement: SQL编辑器支持多行输入
SQL编辑器组件SHALL支持多行文本输入，允许用户自由编写SQL查询语句。

#### Scenario: 用户输入多行SQL
- **WHEN** 用户在SQL编辑器中输入包含换行的SQL语句
- **THEN** 编辑器正确显示多行文本
- **AND** 换行符被正确保留

### Requirement: SQL编辑器支持基础编辑操作
SQL编辑器组件SHALL支持复制、粘贴、剪切、撤销、重做等基础编辑操作。

#### Scenario: 用户使用快捷键复制粘贴
- **WHEN** 用户选中文本并按下 Ctrl+C
- **AND** 用户将光标移动到新位置并按下 Ctrl+V
- **THEN** 选中的文本被复制到新位置

#### Scenario: 用户使用快捷键剪切
- **WHEN** 用户选中文本并按下 Ctrl+X
- **THEN** 选中的文本被移除并保存到剪贴板

#### Scenario: 用户使用快捷键撤销操作
- **WHEN** 用户执行了文本输入或删除操作
- **AND** 用户按下 Ctrl+Z
- **THEN** 上一次操作被撤销，文本恢复到之前状态

#### Scenario: 用户使用快捷键重做操作
- **WHEN** 用户执行了撤销操作
- **AND** 用户按下 Ctrl+Y
- **THEN** 被撤销的操作被恢复

### Requirement: SQL编辑器支持Tab缩进
SQL编辑器组件SHALL支持Tab键插入缩进空格，而非默认的焦点跳转行为。

#### Scenario: 用户按Tab键插入缩进
- **WHEN** 用户在编辑器中按下 Tab 键
- **THEN** 在光标位置插入2个空格字符
- **AND** 如果有选中的文本，则在选中文本每行前插入2个空格

### Requirement: SQL编辑器支持光标定位
SQL编辑器组件SHALL支持通过鼠标点击或方向键任意定位光标位置。

#### Scenario: 用户点击定位光标
- **WHEN** 用户点击编辑器内任意位置
- **THEN** 光标移动到点击位置

#### Scenario: 用户使用方向键移动光标
- **WHEN** 用户按下方向键（上/下/左/右）
- **THEN** 光标按相应方向移动

### Requirement: SQL内容状态管理
系统SHALL使用前端状态管理保存当前SQL内容，确保组件间数据同步。

#### Scenario: SQL内容在状态管理中更新
- **WHEN** 用户在SQL编辑器中输入或修改文本
- **THEN** 当前SQL内容被实时更新到全局状态

#### Scenario: 导出操作获取SQL内容
- **WHEN** 用户点击导出按钮
- **THEN** 系统从全局状态中获取当前SQL内容
- **AND** 将SQL传递给导出功能执行

### Requirement: SQL编辑器集成到主界面
SQL编辑器组件SHALL集成到主界面的SQL输入区，与数据源选择区协调布局。

#### Scenario: SQL编辑器在主界面显示
- **WHEN** 用户打开应用主界面
- **THEN** SQL编辑器显示在界面上半部分
- **AND** 编辑器占据可用宽度的大部分区域

#### Scenario: 数据源区折叠后编辑器扩展
- **WHEN** 用户折叠左侧数据源配置区
- **THEN** SQL编辑器自动扩展占据更多水平空间

## MODIFIED Requirements

### Requirement: SQL编辑器集成到主界面
SQL编辑器组件SHALL集成到主界面的SQL输入区，并与导出按钮协调布局。

#### Scenario: SQL编辑器在主界面显示
- **WHEN** 用户打开应用主界面
- **THEN** SQL编辑器显示在界面上半部分
- **AND** 编辑器占据可用宽度的大部分区域
- **AND** 编辑器下方显示导出按钮

#### Scenario: 导出按钮集成到SQL编辑器区域
- **WHEN** 用户查看SQL编辑器区域
- **THEN** 在编辑器下方工具栏显示"导出"按钮
- **AND** 按钮使用主色调（蓝色）突出显示
- **AND** 按钮图标使用导出相关图标

#### Scenario: 数据源区折叠后编辑器扩展
- **WHEN** 用户折叠左侧数据源配置区
- **THEN** SQL编辑器自动扩展占据更多水平空间
- **AND** 导出按钮位置相应调整

### Requirement: SQL内容状态管理
系统SHALL使用前端状态管理保存当前SQL内容，确保导出操作能正确获取SQL。

#### Scenario: SQL内容在状态管理中更新
- **WHEN** 用户在SQL编辑器中输入或修改文本
- **THEN** 当前SQL内容被实时更新到全局状态
- **AND** 状态变化触发编辑器UI更新

#### Scenario: 导出操作获取SQL内容
- **WHEN** 用户点击导出按钮
- **THEN** 系统从全局状态中获取当前SQL内容
- **AND** 验证SQL不为空
- **AND** 将SQL传递给导出弹窗组件

#### Scenario: 导出弹窗获取当前SQL
- **WHEN** 导出弹窗打开
- **THEN** 系统从全局状态获取当前SQL内容
- **AND** 将SQL作为导出命令的参数
- **AND** 用户确认后执行导出

## ADDED Requirements

### Requirement: 导出按钮交互
系统SHALL在SQL编辑器区域提供导出按钮，并处理按钮的交互逻辑。

#### Scenario: 点击导出按钮
- **WHEN** 用户在SQL编辑器区域点击"导出"按钮
- **AND** 已选择源数据源
- **AND** SQL编辑器不为空
- **THEN** 系统打开统一导出配置弹窗

#### Scenario: 未选择数据源时点击导出
- **WHEN** 用户点击导出按钮
- **AND** 未选择源数据源
- **THEN** 系统显示提示"请先选择数据源"
- **AND** 使用 Ant Design message 组件显示
- **AND** 不打开导出弹窗

#### Scenario: SQL为空时点击导出
- **WHEN** 用户点击导出按钮
- **AND** SQL编辑器内容为空或仅包含空白字符
- **THEN** 系统显示提示"请先输入SQL语句"
- **AND** 使用 Ant Design message 组件显示
- **AND** 不打开导出弹窗

#### Scenario: 导出按钮加载状态
- **WHEN** 导出操作正在进行中
- **THEN** 导出按钮显示加载状态
- **AND** 禁用按钮防止重复点击
- **AND** 直到当前导出完成或弹窗关闭
