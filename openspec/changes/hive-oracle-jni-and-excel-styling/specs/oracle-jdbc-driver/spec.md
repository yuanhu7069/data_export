## ADDED Requirements

### Requirement: Oracle JDBC 驱动初始化
系统SHALL通过 JNI 初始化 Oracle JDBC 驱动，建立与 Oracle 数据库的连接。

#### Scenario: 成功初始化 Oracle 驱动
- **WHEN** 应用启动时初始化 Oracle 驱动
- **AND** `lib/` 目录存在 Oracle JDBC jar 文件 (ojdbc8.jar)
- **AND** 系统已安装 Java 8+ 并配置 JAVA_HOME
- **THEN** 驱动初始化成功
- **AND** 可以建立 Oracle 数据库连接

#### Scenario: Java 环境缺失
- **WHEN** 初始化 Oracle 驱动时
- **AND** 系统未安装 Java 或 JAVA_HOME 未配置
- **THEN** 返回错误 "Java 环境未配置，请安装 Java 8+ 并设置 JAVA_HOME"

#### Scenario: JDBC jar 缺失
- **WHEN** 初始化 Oracle 驱动时
- **AND** `lib/` 目录不存在 Oracle JDBC jar 文件
- **THEN** 返回错误 "Oracle JDBC 驱动文件缺失，请检查 lib 目录"

### Requirement: Oracle SQL 查询执行
系统SHALL支持通过 Oracle JDBC 驱动执行 SQL 查询并返回结果。

#### Scenario: 执行简单查询
- **WHEN** 用户执行 Oracle SQL 查询
- **AND** 连接已建立
- **THEN** 系统通过 JNI 调用 Statement.executeQuery()
- **AND** 返回查询结果集

#### Scenario: 使用 DUAL 表测试连接
- **WHEN** 执行 "SELECT 1 FROM DUAL"
- **THEN** 成功返回结果
- **AND** 结果包含单列单行的值 1

#### Scenario: 处理 NULL 值
- **WHEN** 查询结果包含 NULL 值
- **THEN** NULL 值正确转换为 JSON null
- **AND** 不引发错误或异常

#### Scenario: 处理不同数据类型
- **WHEN** 查询结果包含 VARCHAR2/NUMBER/DATE/TIMESTAMP/CLOB 类型
- **THEN** 所有类型正确转换为对应的 JSON 值
- **AND** NUMBER 类型高精度值使用字符串表示避免精度丢失

#### Scenario: 查询执行失败
- **WHEN** 执行无效的 Oracle SQL 语句
- **THEN** 捕获 Java 异常
- **AND** 返回错误信息包含原始 SQL 错误消息和 ORA 错误码
