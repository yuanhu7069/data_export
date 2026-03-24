## 1. JNI 基础框架实现

- [x] 1.1 在 `jdbc_bridge.rs` 中添加 JVM 单例初始化（使用 `std::sync::Once`）
- [x] 1.2 实现 `JavaVM` 和 `JNIEnv` 的线程安全获取方法
- [x] 1.3 添加 Java 类路径构建（包含 lib 目录所有 jar 文件）
- [x] 1.4 实现 Java 异常捕获和转换为 `JdbcError`

## 2. Hive JDBC 驱动实现

- [x] 2.1 修改 `hive/mod.rs` 的 `execute_query` 方法，调用实际 JNI
- [x] 2.2 使用 JNI 调用 `Class.forName("org.apache.hive.jdbc.HiveDriver")`
- [x] 2.3 使用 JNI 调用 `DriverManager.getConnection()` 建立连接
- [x] 2.4 使用 JNI 调用 `Statement.executeQuery()` 执行查询
- [x] 2.5 遍历 `ResultSet` 获取列名和数据行
- [x] 2.6 实现数据类型映射（STRING/INT/BIGINT/DOUBLE/DECIMAL/DATE/TIMESTAMP → JSON）
- [x] 2.7 添加 NULL 值处理
- [x] 2.8 添加错误处理和日志记录

## 3. Oracle JDBC 驱动实现

- [x] 3.1 修改 `oracle/mod.rs` 的 `execute_query` 方法，调用实际 JNI
- [x] 3.2 使用 JNI 调用 `Class.forName("oracle.jdbc.driver.OracleDriver")`
- [x] 3.3 使用 JNI 调用 `DriverManager.getConnection()` 建立连接
- [x] 3.4 使用 JNI 调用 `Statement.executeQuery()` 执行查询
- [x] 3.5 遍历 `ResultSet` 获取列名和数据行
- [x] 3.6 实现数据类型映射（VARCHAR2/NUMBER/DATE/TIMESTAMP/CLOB → JSON）
- [x] 3.7 高精度 NUMBER 类型使用字符串表示
- [x] 3.8 添加 NULL 值处理
- [x] 3.9 添加错误处理和日志记录

## 4. Excel 样式实现

- [x] 4.1 在 `export.rs` 中添加表头样式 Format（深蓝背景 + 白色粗体）
- [x] 4.2 添加数据行斑马纹样式 Format（奇数行白色/偶数行浅灰）
- [x] 4.3 添加单元格边框样式
- [x] 4.4 实现列宽自动计算函数（字符数 × 1.2 + 2，最小8最大50）
- [x] 4.5 中文字符宽度按 2 个字符计算
- [x] 4.6 修改 `export_to_excel` 函数应用上述样式
- [x] 4.7 样式对象复用优化，避免重复创建

## 5. Excel 样式配置

- [x] 5.1 在 `FileExportConfig` 结构体添加 `apply_styling: bool` 字段
- [x] 5.2 在 `exportStore` 中添加样式开关状态管理
- [x] 5.3 在前端文件导出配置界面添加"应用样式"复选框
- [x] 5.4 根据配置决定是否应用样式
- [x] 5.5 配置持久化到 localStorage

## 6. 错误处理和测试

- [x] 6.1 添加 Java 环境检查（JAVA_HOME）
- [x] 6.2 添加 JDBC jar 文件存在性检查
- [x] 6.3 添加友好的错误提示信息
- [x] 6.4 测试 Hive 连接和查询
- [x] 6.5 测试 Oracle 连接和查询
- [x] 6.6 测试 Excel 样式导出
- [x] 6.7 测试无样式 Excel 导出
- [x] 6.8 测试大数量数据导出性能

## 7. 文档和清理

- [x] 7.1 更新 README 添加 Java 环境要求
- [x] 7.2 添加 JDBC jar 文件放置说明
- [x] 7.3 清理调试代码
- [x] 7.4 添加代码注释
- [x] 7.5 验证所有功能符合 spec 要求
