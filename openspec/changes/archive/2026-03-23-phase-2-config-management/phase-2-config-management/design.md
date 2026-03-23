## Context

**当前状态**：
- 阶段一（基础框架）已完成
- Tauri + React + TypeScript + Ant + Zustand 基础架构已搭建
- IPC 通信机制已建立
- 项目目录结构已创建
- 开发工具链（ESLint, Prettier）已配置

**项目背景**：
根据《数据导出工具需求说明文档》和《架构设计文档》，阶段二需要实现配置管理、加密、日志系统等基础设施功能，阶段三需要集成数据库驱动和文件读写功能，为后续的数据源管理和数据导出功能提供技术支撑。

**约束条件**：
- 必须使用 Rust 标准库和推荐的加密库（rust-argon2, aes-gcm）
- 日志系统必须支持文件轮转和自动清理
- 配置文件存储在 Windows APPDATA 目录
- 密码必须加密存储，不能明文保存
- 日志保留30天，单文件最大10MB
- 数据源驱动需要统一接口抽象
- Excel/CSV读写需要支持大文件
- Hive/Oracle 使用 JDBC-JNI 模式，依赖 Java 运行时
- JDBC jar 包存储在 `lib/` 目录，打包时内嵌到应用
- 数据库认证方式仅支持用户名密码，不支持 Kerberos

**利益相关者**：
- 开发团队：需要清晰的模块接口和文档
- 用户：需要稳定的配置存储和良好的日志记录
- 运维人员：需要清晰的日志和错误信息

## Goals / Non-Goals

**Goals：**
- 实现配置文件的增删改查，支持 JSON 格式
- 实现 AES-256-GCM 加密算法，加密敏感数据（如密码）
- 实现完整的日志系统，支持多级别、文件轮转、自动清理
- 扩展 Zustand store，支持配置管理
- 集成 MySQL、Oracle、TiDB、Hive JDBC 驱动
- 集成 Excel、CSV 读写库
- 实现统一的错误处理机制
- 提供配置管理的后端 API
- 确保所有模块有完整的单元测试

**Non-Goals：**
- 不实现数据库连接池（在后续阶段优化）
- 不实现远程日志收集（仅本地日志）
- 不实现配置版本控制（仅简单持久化）
- 不实现高级 Excel 功能（如公式、图表）
- 不实现数据库查询优化（在后续阶段）

## Decisions

### 1. 配置存储方案

**决策**：使用 JSON 文件作为配置存储格式

**理由**：
- JSON 是标准的可读文本格式，便于调试和手工修改
- Rust 有成熟的 serde_json 库，序列化/反序列化性能好
- 前端和后端都支持 JSON，数据传输方便
- 配置体积小，易于版本控制

**存储位置**：
- Windows: `%APPDATA%/data_export/config/`
- 配置文件：
  - `data_sources.json` - 数据源配置
  - `app_settings.json` - 应用设置
  - `sql_history.json` - SQL 历史记录

**替代方案考虑**：
- SQLite：功能强大但过度设计，增加复杂度
- TOML/YAML：格式不够直观，不如 JSON 通用
- 二进制格式：不便于调试，维护困难

### 2. 加密算法选择

**决策**：使用 AES-256-GCM 进行数据加密，PBKDF2 进行密钥派生

**理由**：
- AES-256-GCM 是 NIST 认证的加密算法，安全性高
- GCM 模式提供认证加密，防止篡改
- Rust 的 aes-gcm 库性能好，API 简洁
- PBKDF2 是标准的密钥派生函数，防止暴力破解

**实现策略**：
- 使用 rust-argon2 替代 PBKDF2（更安全的内存硬哈希）
- 密钥存储在内存中，不持久化
- 加密密码字段，其他明文存储
- 使用环境变量或用户输入作为密钥源（后期可扩展）

**替代方案考虑**：
- ChaCha20-Poly1305：性能好但 AES 硬件加速更常见
- 软件加密库：性能不如硬件加速的 AES
- 明文存储：完全不符合安全要求

### 3. 日志框架选择

**决策**：使用 tracing + tracing-appender 实现日志系统

**理由**：
- tracing 是 Rust 生态推荐的日志框架，功能强大
- 支持结构化日志，便于查询和分析
- tracing-appender 提供文件轮转功能
- 支持多种日志输出（文件、控制台）
- 性能优秀，适合生产环境

**配置**：
- 日志级别：Debug（开发）、Info（生产）
- 日志格式：时间戳 - [级别] - 模块名 - 消息
- 文件轮转：单文件最大 10MB
- 保留策略：保留最近 30 天的日志
- 日志路径：`%APPDATA%/data_export/logs/`

**替代方案考虑**：
- log + env_logger：功能简单，不支持结构化日志
- fern：功能强大但 API 较复杂
- 手动实现：重复造轮，可靠性不高

### 4. 错误处理策略

**决策**：使用 thiserror 定义错误类型，anyhow 进行错误传播

**理由**：
- thiserror 提供优雅的错误类型定义，自动实现 Display 和 Error trait
- anyhow 简化错误传播，提供上下文信息
- 区分内部错误和用户错误，提供友好的错误提示
- 支持错误链（source），便于调试

**错误类型**：
```rust
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("配置文件读取失败: {0}")]
    ReadError(#[from] std::io::Error),
    
    #[error("配置文件格式错误: {0}")]
    ParseError(String),
    
    #[error("加密失败: {0}")]
    EncryptionError(String),
    
    #[error("解密失败: {0}")]
    DecryptionError(String),
}
```

**替代方案考虑**：
- 仅使用 anyhow：类型不明确，难以区分错误类型
- 手动定义：重复工作，容易出错
- panic/unwrap：不适合生产环境，用户体验差

### 5. 数据源驱动集成策略

**决策**：混合方案 - MySQL/TiDB 使用纯 Rust 驱动，Oracle/Hive 使用 JDBC-JNI 桥接

**理由**：
- MySQL/TiDB：成熟的纯 Rust 驱动（mysql_async），性能好，无需 Java 运行时
- Oracle/Hive：缺乏成熟的纯 Rust 驱动，JDBC-JNI 是唯一可行的方案
- 混合方案兼顾性能和功能完整性
- 实际使用场景：80% 查询来自 Hive → Excel，Hive 支持是核心需求

**架构设计**：
```
数据源抽象层 (trait DatabaseDriver)
    ├── MySQL/TiDB 分支
    │   └── mysql_async (纯 Rust)
    ├── Oracle 分支
    │   └── JDBC-JNI (jni-rs + ojdbc8.jar)
    └── Hive 分支
        └── JDBC-JNI (jni-rs + hive-jdbc-uber-2.6.5.0-292.jar)
```

**驱动选择**：

| 数据源 | 技术方案 | Rust Crate | 依赖 |
|--------|----------|-----------|------|
| **MySQL** | 纯 Rust 驱动 | mysql_async | 无额外依赖 |
| **TiDB** | 复用 MySQL 驱动 | mysql_async | 无额外依赖（协议兼容） |
| **Oracle** | JDBC-JNI 桥接 | jni-rs | Java JRE, ojdbc8-23.5.0.24.07.jar |
| **Hive** | JDBC-JNI 桥接 | jni-rs | Java JRE, hive-jdbc-uber-2.6.5.0-292.jar |

**JDBC-JNI 技术栈**：
- JNI 库：`jni-rs`（Rust 官方推荐，生态活跃）
- Java 版本：Java 8（ojdbc8 和 Hive JDBC 都支持）
- 打包策略：测试时打包，内嵌精简 JRE 到应用目录
- jar 包位置：`lib/` 目录，包含：
  - `hive-jdbc-uber-2.6.5.0-292.jar`（已准备）
  - `ojdbc8-23.5.0.24.07.jar`（已准备）

**认证方式**：
- MySQL/TiDB：用户名 + 密码
- Oracle：用户名 + 密码（不支持 Kerberos）
- Hive：用户名 + 密码（不支持 Kerberos）
- 所有密码在配置文件中加密存储（AES-256-GCM）

**实现优先级**（基于实际使用场景）：
1. **Hive JDBC-JNI 桥接**（优先级最高，80% 场景）
2. **Excel 文件写入**（配合 Hive）
3. **MySQL/TiDB mysql_async 驱动**（15% 场景）
4. **Oracle JDBC-JNI 桥接**（5% 场景，可以延后）

**接口设计**：
```rust
pub trait DatabaseDriver: Send + Sync {
    async fn connect(&self, config: &DatabaseConfig) -> Result<Box<dyn Connection>, DatabaseError>;
    async fn execute_query(&self, sql: &str) -> Result<QueryResult, DatabaseError>;
    async fn test_connection(&self, config: &DatabaseConfig) -> Result<String, DatabaseError>;
    fn driver_name(&self) -> &str;
}

pub enum DatabaseConfig {
    MySQL(MySqlConfig),
    TiDB(MySqlConfig),  // 复用 MySQL 配置
    Oracle(OracleConfig),
    Hive(HiveConfig),
}
```

**打包策略**：
- 开发阶段：使用系统 JRE（如果已安装）
- 测试阶段：打包精简 JRE 到 `jre/` 目录
- 最终交付：内嵌 JRE 到应用，降低使用门槛
- 预计总大小：80-100MB（exe 10MB + jar 20MB + JRE 60MB）

**替代方案考虑**：
- sqlx 统一抽象：不支持 Oracle 和 Hive，不符合核心需求
- 全部 JDBC-JNI：MySQL/TiDB 也会增加 Java 依赖，性能下降
- 全部纯 Rust：Oracle/Hive 无可用驱动，无法实现

**关键风险与缓解**：
- 风险：JDBC-JNI 性能损耗 → 缓解：仅在 Oracle/Hive 使用（20% 场景）
- 风险：应用体积大 → 缓解：打包精简 JRE，降低使用门槛更重要
- 风险：JNI 错误处理复杂 → 缓解：封装统一错误接口，简化前端处理
- 风险：跨语言调试困难 → 缓解：充分的日志记录和单元测试

### 6. 文件读写库选择

**决策**：Excel 使用 calamine + rust_xlsxwriter，CSV 使用 csv 库

**理由**：
- calamine：成熟稳定的 Excel 读取库，支持 .xls 和 .xlsx
- rust_xlsxwriter：高性能的 Excel 写入库，适合大文件
- csv：Rust 官方推荐的 CSV 库，功能完善
- 三者都支持流式读写，内存占用低

**Excel 配置**：
- 支持 .xls 和 .xlsx 格式
- 支持多 sheet 读取/写入
- 支持数据类型自动推断
- 支持样式设置（字体、颜色、边框等）

**CSV 配置**：
- 支持自定义分隔符（逗号、分号、空格等）
- 支持多种编码（UTF-8、GBK 等）
- 支持是否包含表头
- 支持引号转义

**替代方案考虑**：
- 仅支持 Excel 或 CSV：不能满足用户需求
- 使用 Python 库：跨语言集成复杂
- 自己实现：重复造轮，可靠性低

### 7. Zustand Store 扩展

**决策**：创建 configStore 和 sqlHistoryStore 两个独立的 store

**理由**：
- 配置管理和 SQL 历史记录是两个独立的功能
- 分离 store 便于维护和测试
- Zustand 支持多 store，不影响性能

**configStore 设计**：
```typescript
interface ConfigState {
  appSettings: AppSettings | null;
  isLoading: boolean;
  error: string | null;
  
  loadSettings: () => Promise<void>;
  saveSettings: (settings: AppSettings) => Promise<void>;
  exportConfig: () => Promise<string>;
  importConfig: (json: string) => Promise<void>;
}
```

**sqlHistoryStore 设计**：
```typescript
interface SqlHistoryState {
  history: SqlHistoryItem[];
  maxCount: number;
  
  addHistory: (sql: string, dataSourceId: string) => void;
  clearHistory: () => void;
  exportHistory: () => string;
  importHistory: (json: string) => void;
}
```

**替代方案考虑**：
- 单一 store：状态过多，维护困难
- Redux Toolkit：过于复杂，Zustand 足够
- React Context：性能差，不适合全局状态

### 8. 配置管理 API 设计

**决策**：提供完整的 CRUD API 和配置管理 API

**API 列表**：
```rust
// 配置管理
#[tauri::command]
async fn get_app_config() -> Result<AppConfig, String>

#[tauri::command]
async fn update_app_config(config: AppConfig) -> Result<(), String>

#[tauri::command]
async fn export_config() -> Result<String, String>

#[tauri::command]
async fn import_config(json: String) -> Result<(), String>

// 日志管理
#[tauri::command]
async fn get_logs(limit: usize) -> Result<Vec<LogEntry>, String>

#[tauri::command]
async fn clear_logs() -> Result<(), String>
```

**替代方案考虑**：
- 仅提供基础 API：功能不完整，前端需要多次调用
- 手动配置文件：用户体验差，不推荐

## Risks / Trade-offs

**风险1：加密性能问题**
→ 风险：AES 加密可能影响配置加载速度
→ 缓解措施：仅在配置文件读取时加密/解密，避免频繁操作

**风险2：日志文件占用磁盘**
→ 风险：长期运行可能产生大量日志文件
→ 缓解措施：实现自动清理策略（30天），限制单文件大小（10MB）

**风险3：JDBC-JNI 集成复杂度**
→ 风险：跨语言调用增加复杂度，错误处理困难
→ 缓解措施：封装统一的 JDBC 错误接口，完善的单元测试

**风险4：Java 运行时依赖**
→ 风险：应用体积增加，JRE 兼容性问题
→ 缓解措施：打包精简 Java 8 JRE，测试主流操作系统

**风险5：Excel 大文件内存占用**
→ 风险：读取大 Excel 文件可能导致内存溢出
→ 缓解措施：使用流式读取，限制单次读取行数

**风险6：配置文件损坏**
→ 风险：异常关机或崩溃可能导致配置文件损坏
→ 缓解措施：写入前备份，使用原子写入操作

**权衡1：配置加密 vs 性能**
→ 加密更安全但增加 CPU 开销
→ 决策：仅加密敏感字段（密码），其他明文存储

**权衡2：日志详细度 vs 性能**
→ Debug 日志详细但影响性能
→ 决策：生产环境使用 Info 级别，开发环境使用 Debug

**权衡3：驱动完整性 vs 开发时间**
→ 集成所有驱动更完善但开发时间长
→ 决策：阶段二优先集成 MySQL，后续阶段逐步添加其他驱动

## Migration Plan

**阶段二：配置管理模块（Week 2-3）**

**Week 1: 配置存储基础**
1. 创建 `src-tauri/src/config/` 目录
2. 实现 `ConfigManager` 结构体，处理配置文件读写
3. 定义 `AppConfig`、`AppSettings` 等数据结构
4. 实现配置文件的增删改查
5. 单元测试：配置管理功能

**Week 2: 加密与日志**
1. 创建 `src-tauri/src/crypto/` 目录
2. 实现 `CryptoService`，提供加密/解密 API
3. 集成 tracing 日志框架
4. 创建 `src-tauri/src/logging/` 目录
5. 实现日志轮转和自动清理
6. 单元测试：加密和日志功能

**Week 3: 前端集成**
1. 创建 `src/stores/configStore.ts`
2. 实现配置加载和保存的 Tauri 命令
3. 创建配置管理 UI 组件（基础界面）
4. 实现主题切换功能
5. 集成测试：前后端配置同步

**阶段三：数据库与文件处理（Week 3-4）**

**Week 1: Hive 核心驱动（优先级最高）**
1. 创建 `src-tauri/src/database/` 目录
2. 创建 `src-tauri/src/jdbc/` 目录（JDBC-JNI 桥接层）
3. 定义 `DatabaseDriver` trait
4. 集成 jni-rs 库
5. 实现 JDBC-JNI 桥接基础架构
6. 实现 Hive JDBC 驱动（使用 hive-jdbc-uber-2.6.5.0-292.jar）
7. 单元测试：Hive 连接和查询

**Week 2: 文件读写（配合 Hive）**
1. 添加 calamine、rust_xlsxwriter、csv 依赖
2. 创建 `src-tauri/src/fileio/` 目录
3. 实现 `ExcelWriter`（Hive → Excel 的核心）
4. 实现 `ExcelReader`（Excel 作为数据源）
5. 实现 `CsvReader` 和 `CsvWriter`
6. 实现 `FileIO` trait 统一接口
7. 单元测试：文件读写功能

**Week 3: MySQL/TiDB 和扩展**
1. 集成 mysql_async 库
2. 实现 MySQL 驱动
3. 实现 TiDB 驱动（复用 MySQL）
4. 实现 Oracle JDBC 驱动（使用 ojdbc8-23.5.0.24.07.jar，可延后）
5. 实现 `DriverManager` 统一管理
6. 单元测试：MySQL/TiDB 连接和查询
7. 集成测试：完整的数据源管理流程

**回滚策略**：
- 每个阶段完成后提交代码，便于回滚
- 使用 Git 分支管理，每个阶段一个 commit
- 保留配置文件备份（备份到 `config_backup/`）
- 如果驱动集成失败，可以先跳过，后续再处理

## Open Questions

1. **问**: 是否需要支持配置文件的版本控制？
   **说明**: 是否需要在配置更新时保留历史版本，支持回滚？
   **影响**: 影响存储复杂度和用户功能
   **决策时机**: 实现阶段二时评估用户需求

2. **问**: 日志是否需要支持远程上传？
   **说明**: 是否需要将错误日志上传到服务器进行分析和监控？
   **影响**: 影响网络、隐私和架构复杂度
   **决策时机**: 实现阶段二时评估运维需求

3. **问**: 精简 JRE 如何获取？
   **说明**: 是否使用官方 jlink 工具生成，还是下载社区精简版本？
   **影响**: 影响 JRE 体积和兼容性
   **决策时机**: 需要测试数据源时确定

4. **问**: 是否需要支持配置文件的导出/导入功能？
   **说明**: 用户是否需要导出配置文件到其他机器？
   **影响**: 影响用户体验和安全性
   **决策时机**: 实现阶段二时根据用户反馈决定

5. **问**: Oracle 驱动的集成优先级？
   **说明**: Oracle JDBC-JNI 集成复杂度较高，是否延后到后续阶段？
   **影响**: 影响阶段三的工作量和交付范围
   **决策时机**: Week 3 开始前确认（Hive 和 MySQL/TiDB 优先）

## 技术决策总结

### 数据源驱动选型

| 数据源 | 技术方案 | Rust Crate | jar 包 | JRE | 优先级 |
|--------|----------|-----------|--------|-----|--------|
| MySQL | 纯 Rust | mysql_async | 无 | 无 | 高 |
| TiDB | 纯 Rust | mysql_async | 无 | 无 | 高 |
| Hive | JDBC-JNI | jni-rs | hive-jdbc-uber-2.6.5.0-292.jar | Java 8 | **最高** |
| Oracle | JDBC-JNI | jni-rs | ojdbc8-23.5.0.24.07.jar | Java 8 | 中 |

### 实施顺序

1. **Week 1-2**: 配置管理、加密、日志（阶段二）
2. **Week 3**: Hive JDBC-JNI + Excel 写入（核心场景，80% 查询）
3. **Week 4**: MySQL/TiDB + CSV（次要场景，15% 查询）
4. **Week 4+**: Oracle（延后，5% 查询）
5. **测试阶段**: 打包 JRE，端到端测试
6. **交付阶段**: 生成最终安装包（约 80-100MB）
