## Context

当前 Hive 和 Oracle 驱动已实现连接功能，但 `execute_query` 只是占位符，无法实际执行 SQL 查询。Excel 导出功能已可用，但样式较为简单，缺少专业的视觉效果。

## Goals / Non-Goals

**Goals:**
- 实现完整的 Hive JDBC 驱动，支持 SQL 查询执行
- 实现完整的 Oracle JDBC 驱动，支持 SQL 查询执行
- 美化 Excel 导出样式，添加表头样式、交替行颜色、列宽自适应

**Non-Goals:**
- 不实现 Hive/Oracle 的写入功能（INSERT/UPDATE/DELETE）
- 不改变 CSV 导出格式
- 不添加 Excel 图表或其他高级功能

## Decisions

### 1. JNI 实现方案：使用 `jni` crate 调用 JVM

**决策**: 使用 `jni` crate 实现 Rust 到 Java 的调用。

**实现步骤**:
1. 使用 `JavaVM` 和 `JNIEnv` 初始化 JVM
2. 调用 `Class.forName()` 加载 JDBC 驱动
3. 调用 `DriverManager.getConnection()` 获取连接
4. 使用 `Statement.executeQuery()` 执行查询
5. 遍历 `ResultSet` 获取元数据和行数据

**替代方案考虑**:
- 使用独立 Java 进程通过 IPC 通信：更复杂，延迟更高
- 使用现有 Rust 原生驱动：Hive 无成熟 Rust 驱动，Oracle 无开源 Rust 驱动

**理由**: JNI 是标准方案，`jni` crate 提供安全的 Rust 绑定，性能最好。

### 2. JVM 生命周期管理

**决策**: 使用单例模式管理 `JavaVM`，应用生命周期内保持 JVM 存活。

**实现细节**:
- 在 `JdbcBridge::init()` 中初始化 JVM（仅一次）
- 使用 `std::sync::Once` 或 `lazy_static` 确保线程安全
- 应用退出时自动关闭 JVM

**风险**: JVM 初始化失败会导致整个驱动不可用。

### 3. 数据类型映射

**决策**: Hive/Oracle 的 JDBC 类型统一转换为字符串后解析为 JSON Value。

| JDBC 类型 | Rust 处理方式 |
|-----------|---------------|
| VARCHAR/STRING | 作为字符串 |
| INTEGER/BIGINT | 解析为 i64 |
| DECIMAL/NUMERIC | 解析为 f64 |
| DATE/TIMESTAMP | 作为字符串（ISO 格式）|
| NULL | 转换为 serde_json::Value::Null |

### 4. Excel 样式方案

**决策**: 使用 `rust_xlsxwriter` 的 Format API 实现样式。

**样式设计**:
- 表头：深蓝色背景(#4472C4) + 白色粗体文字 + 细边框
- 数据行：交替浅灰/白色背景（斑马纹效果）
- 列宽：根据内容自动调整（字符数 × 1.2 + 2）
- 边框：所有单元格细边框

**替代方案考虑**:
- 使用 `xlsx-rs`：功能较少，不支持样式
- 使用 `calamine`：只读库

**理由**: `rust_xlsxwriter` 已集成，功能丰富，文档完善。

### 5. 错误处理策略

**决策**: JNI 调用错误转换为 `DatabaseError::QueryError`，包含 Java 异常信息。

**异常捕获**:
```rust
// 检查 Java 异常
if env.exception_check()? {
    let ex = env.exception_occurred()?;
    env.exception_clear()?;
    let msg = env.call_method(...)?; // 获取异常消息
    return Err(JdbcError::Query(msg));
}
```

## Risks / Trade-offs

| 风险 | 影响 | 缓解措施 |
|------|------|----------|
| JVM 初始化失败 | 高 | 提供清晰的错误信息，指导用户配置 JAVA_HOME |
| JDBC jar 缺失 | 高 | 运行时检查 jar 文件存在性，给出友好提示 |
| 内存占用增加 | 中 | JVM 配置合理堆内存（默认 256MB）|
| 数据类型转换精度损失 | 低 | DECIMAL 类型使用字符串传输，避免精度丢失 |
| Excel 样式性能影响 | 低 | 样式对象复用，每 100 行批量写入 |

## Migration Plan

**部署步骤**:
1. 确保用户已安装 Java 8+ 并配置 JAVA_HOME
2. 确保 `lib/` 目录包含 Hive/Oracle JDBC jar 文件
3. 更新应用版本
4. 测试 Hive/Oracle 连接和查询

**回滚策略**:
- 如出现问题，TiDB/MySQL 驱动不受影响
- 可单独禁用 Hive/Oracle 驱动

## Open Questions

1. **Java 版本要求**: 是否限定 Java 8+，还是支持 Java 11+？
2. **JDBC jar 分发**: 是否随应用打包，还是用户自行下载？
3. **Excel 样式配置**: 是否需要提供样式选项（简约/专业/无样式）？
