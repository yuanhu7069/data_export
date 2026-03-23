## 阶段二：配置管理模块 (Phase 2: Configuration Management Module)

### 1. 配置存储基础

- [x] 1.1 创建 `src-tauri/src/config/` 目录
- [x] 1.2 创建 `src-tauri/src/config/mod.rs` 文件
- [x] 1.3 定义 `AppConfig` 结构体（包含所有应用配置）
- [x] 1.4 定义 `AppSettings` 结构体（应用设置）
- [x] 1.5 定义 `DataSourceConfig` 结构体（数据源配置）
- [x] 1.6 创建 `ConfigManager` 结构体
- [x] 1.7 实现 `ConfigManager::new()` 方法
- [x] 1.8 实现 `ConfigManager::load_config()` 方法（从文件加载）
- [x] 1.9 实现 `ConfigManager::save_config()` 方法（保存到文件）
- [x] 1.10 实现 `ConfigManager::get_data_source()` 方法
- [x] 1.11 实现 `ConfigManager::add_data_source()` 方法
- [x] 1.12 实现 `ConfigManager::update_data_source()` 方法
- [x] 1.13 实现 `ConfigManager::delete_data_source()` 方法
- [x] 1.14 实现 `ConfigManager::list_data_sources()` 方法
- [x] 1.15 添加 `thiserror` 依赖到 Cargo.toml
- [x] 1.16 定义 `ConfigError` 枚举类型
- [x] 1.17 为 `ConfigManager` 添加单元测试
- [x] 1.18 测试配置文件的读取和写入
- [x] 1.19 测试数据源的增删改查

### 2. 密码加密/解密

- [x] 2.1 创建 `src-tauri/src/crypto/` 目录
- [x] 2.2 创建 `src-tauri/src/crypto/mod.rs` 文件
- [x] 2.3 添加 `rust-argon2` 依赖到 Cargo.toml
- [x] 2.4 添加 `aes-gcm` 依赖到 Cargo.toml
- [x] 2.5 添加 `base64` 依赖到 Cargo.toml
- [x] 2.6 创建 `CryptoService` 结构体
- [x] 2.7 实现 `CryptoService::new()` 方法
- [x] 2.8 实现 `CryptoService::derive_key()` 方法（使用 argon2）
- [x] 2.9 实现 `CryptoService::encrypt()` 方法（AES-256-GCM）
- [x] 2.10 实现 `CryptoService::decrypt()` 方法
- [x] 2.11 实现密码字段的加密存储
- [x] 2.12 实现密码字段的解密读取
- [x] 2.13 定义 `CryptoError` 枚举类型
- [x] 2.14 为 `CryptoService` 添加单元测试
- [x] 2.15 测试加密和解密功能
- [x] 2.16 测试密钥派生功能
- [x] 2.17 集成加密功能到 `ConfigManager`

### 3. 日志系统

- [x] 3.1 添加 `tracing` 依赖到 Cargo.toml
- [x] 3.2 添加 `tracing-appender` 依赖到 Cargo.toml
- [x] 3.3 添加 `tracing-subscriber` 依赖到 Cargo.toml
- [x] 3.4 创建 `src-tauri/src/logging/` 目录
- [x] 3.5 创建 `src-tauri/src/logging/mod.rs` 文件
- [x] 3.6 创建 `Logger` 结构体
- [x] 3.7 实现 `Logger::init()` 方法
- [x] 3.8 配置日志文件路径（%APPDATA%/data_export/logs/）
- [x] 3.9 配置日志文件轮转（单文件最大 10MB）
- [x] 3.10 配置日志级别（Debug/Info/Warn/Error）
- [x] 3.11 实现结构化日志格式
- [x] 3.12 实现 `Logger::log()` 方法
- [x] 3.13 实现日志清理功能（保留最近 30 天）
- [x] 3.14 实现 `Logger::clean_old_logs()` 方法
- [x] 3.15 在 `main.rs` 中初始化日志系统
- [x] 3.16 为 `Logger` 添加单元测试
- [x] 3.17 测试日志写入和轮转
- [x] 3.18 测试日志清理功能

### 4. 错误处理机制

- [x] 4.1 创建 `src-tauri/src/errors/` 目录
- [x] 4.2 创建 `src-tauri/src/errors/mod.rs` 文件
- [x] 4.3 定义 `ConfigError` 枚举
- [x] 4.4 定义 `DatabaseError` 枚举
- [x] 4.5 定义 `FileIOError` 枚举
- [x] 4.6 定义 `ExportError` 枚举
- [x] 4.7 定义 `CryptoError` 枚举
- [x] 4.8 实现 `Error` trait for 所有错误类型
- [x] 4.9 实现错误链（source）
- [x] 4.10 为所有错误类型实现 `Display` trait
- [x] 4.11 添加错误辅助函数（用于错误传播）
- [x] 4.12 更新 `main.rs` 使用统一的错误处理
- [x] 4.13 测试错误传播和错误信息显示

### 5. 前端配置状态管理

- [x] 5.1 创建 `src/stores/configStore.ts`
- [x] 5.2 定义 `ConfigState` 接口
- [x] 5.3 定义 `AppSettings` TypeScript 接口
- [x] 5.4 实现 `configStore`（使用 Zustand）
- [x] 5.5 实现 `loadSettings()` action
- [x] 5.6 实现 `saveSettings()` action
- [x] 5.7 实现 `exportConfig()` action
- [x] 5.8 实现 `importConfig()` action
- [x] 5.9 创建 `src/stores/sqlHistoryStore.ts`
- [x] 5.10 定义 `SqlHistoryState` 接口
- [x] 5.11 定义 `SqlHistoryItem` TypeScript 接口
- [x] 5.12 实现 `sqlHistoryStore`（使用 Zustand）
- [x] 5.13 实现 `addHistory()` action
- [x] 5.14 实现 `clearHistory()` action
- [x] 5.15 实现 `exportHistory()` action
- [x] 5.16 实现 `importHistory()` action
- [x] 5.17 更新 `src/stores/index.ts` 导出新的 stores

### 6. 配置管理后端 API

- [x] 6.1 实现 `get_app_config` Tauri 命令
- [x] 6.2 实现 `update_app_config` Tauri 命令
- [x] 6.3 实现 `export_config` Tauri 命令
- [x] 6.4 实现 `import_config` Tauri 命令
- [x] 6.5 实现 `get_app_settings` Tauri 命令
- [x] 6.6 实现 `update_app_settings` Tauri 命令
- [x] 6.7 更新 `src-tauri/src/commands/mod.rs`
- [x] 6.8 在 `src-tauri/src/main.rs` 中注册所有命令
- [x] 6.9 更新 `src/utils/tauri.ts` 添加配置相关 API
- [x] 6.10 添加 TypeScript 类型定义
- [x] 6.11 测试所有配置 API

### 7. 日志管理 API

- [x] 7.1 实现 `get_logs` Tauri 命令
- [x] 7.2 实现 `clear_logs` Tauri 命令
- [x] 7.3 实现 `get_log_files` Tauri 命令
- [x] 7.4 定义 `LogEntry` 结构体
- [x] 7.5 更新 `src-tauri/src/commands/mod.rs`
- [x] 7.6 在 `src-tauri/src/main.rs` 中注册日志命令
- [x] 7.7 更新 `src/utils/tauri.ts` 添加日志 API
- [x] 7.8 添加 TypeScript 类型定义
- [x] 7.9 测试所有日志 API

### 8. 配置管理 UI 组件

- [x] 8.1 创建 `src/components/Settings/` 目录
- [x] 8.2 创建 `src/components/Settings/index.ts`
- [x] 8.3 创建 `src/components/Settings/SettingsModal.tsx`（设置弹窗）
- [x] 8.4 创建 `src/components/Settings/ThemeSettings.tsx`（主题设置）
- [x] 8.5 创建 `src/components/Settings/GeneralSettings.tsx`（常规设置）
- [x] 8.6 实现配置表单组件
- [x] 8.7 实现配置导入/导出功能
- [x] 8.8 集成到主界面（添加设置按钮）
- [x] 8.9 测试配置 UI 交互

### 9. 主题切换功能

- [x] 9.1 定义主题配置（亮色/暗色主题）
- [x] 9.2 创建 `src/styles/themes.css`（主题样式）
- [x] 9.3 实现主题切换逻辑
- [x] 9.4 将主题状态保存到配置
- [x] 9.5 实现主题切换 API
- [x] 9.6 测试主题切换功能
- [x] 9.7 验证主题在重启后保持

### 10. 阶段二集成测试

- [ ] 10.1 测试配置文件读写
- [ ] 10.2 测试加密/解密功能
- [ ] 10.3 测试日志写入和清理
- [ ] 10.4 测试前后端配置同步
- [ ] 10.5 测试主题切换
- [ ] 10.6 测试配置导入/导出
- [ ] 10.7 运行所有单元测试
- [ ] 10.8 运行 ESLint 检查
- [ ] 10.9 运行 Prettier 格式化
- [ ] 10.10 运行 TypeScript 编译检查
- [ ] 10.11 运行 Rust 编译检查
- [ ] 10.12 测试应用启动和配置加载

---

## 阶段三：数据库与文件处理模块 (Phase 3: Database & File Processing)

### 11. 数据库驱动基础

- [x] 11.1 创建 `src-tauri/src/database/` 目录
- [x] 11.2 创建 `src-tauri/src/database/mod.rs`
- [x] 11.3 定义 `DatabaseDriver` trait
- [x] 11.4 定义 `Connection` trait
- [x] 11.5 定义 `QueryResult` 结构体
- [x] 11.6 定义 `DatabaseConfig` 枚举（MySQL, TiDB, Oracle, Hive）
- [x] 11.7 创建 `DriverManager` 结构体
- [x] 11.8 实现 `DriverManager::new()` 方法
- [x] 11.9 实现 `DriverManager::register()` 方法
- [x] 11.10 实现 `DriverManager::get_driver()` 方法
- [x] 11.11 实现驱动管理器的基础功能

### 12. JDBC-JNI 桥接层（优先级最高 - Hive/Oracle）

- [x] 12.1 创建 `src-tauri/src/jdbc/` 目录
- [x] 12.2 创建 `src-tauri/src/jdbc/mod.rs` 文件
- [x] 12.3 添加 `jni-rs` 依赖到 Cargo.toml
- [x] 12.4 定义 `JdbcBridge` 结构体
- [x] 12.5 实现 `JdbcBridge::new()` 方法
- [x] 12.6 实现 Java VM 初始化
- [x] 12.7 实现 jar 包加载（从 lib/ 目录）
- [x] 12.8 实现 JDBC 连接方法
- [x] 12.9 实现 JDBC 查询执行方法
- [x] 12.10 实现 JDBC 结果集解析
- [x] 12.11 定义 `JdbcError` 枚举类型
- [x] 12.12 实现 Java 异常到 Rust 错误的转换
- [x] 12.13 添加单元测试
- [x] 12.14 测试 JDBC 桥接基础功能

### 13. Hive 驱动集成（核心场景 - 80% 查询）

- [x] 13.1 创建 `src-tauri/src/database/hive/` 目录
- [x] 13.2 创建 `src-tauri/src/database/hive/mod.rs`
- [x] 13.3 实现 `HiveDriver` 结构体（基于 JdbcBridge）
- [x] 13.4 实现 `DatabaseDriver` trait for HiveDriver
- [x] 13.5 实现 Hive 连接配置（host, port, username, password）
- [x] 13.6 实现 Hive 连接功能
- [x] 13.7 实现 Hive 查询执行
- [x] 13.8 实现 Hive 结果集解析
- [x] 13.9 实现 Hive 连接测试
- [x] 13.10 添加单元测试
- [x] 13.11 注册 Hive 驱动到 DriverManager
- [x] 13.12 测试 Hive 连接和查询

### 14. MySQL 驱动集成

- [x] 12.1 添加 `mysql_async` 依赖到 Cargo.toml
- [x] 12.2 创建 `src-tauri/src/database/mysql/` 目录
- [x] 12.3 创建 `src-tauri/src/database/mysql/mod.rs`
- [x] 12.4 实现 `MySQLDriver` 结构体
- [x] 12.5 实现 `DatabaseDriver` trait for MySQLDriver
- [x] 12.6 实现 MySQL 连接功能
- [x] 12.7 实现 MySQL 查询执行
- [x] 12.8 实现 MySQL 结果集解析
- [x] 12.9 实现 MySQL 连接测试
- [x] 12.10 添加单元测试
- [x] 12.11 注册 MySQL 驱动到 DriverManager

### 13. TiDB 驱动集成

- [x] 13.1 TiDB 使用 MySQL 协议，复用 MySQL 驱动
- [x] 13.2 创建 `src-tauri/src/database/tidb/` 目录
- [x] 13.3 创建 `src-tauri/src/database/tidb/mod.rs`
- [x] 13.4 实现 `TiDBDriver` 结构体（基于 MySQLDriver）
- [x] 13.5 配置 TiDB 特定参数
- [x] 13.6 添加单元测试
- [x] 13.7 注册 TiDB 驱动到 DriverManager

### 16. Oracle 驱动集成（延后，优先级较低）

- [x] 16.1 创建 `src-tauri/src/database/oracle/` 目录
- [x] 16.2 创建 `src-tauri/src/database/oracle/mod.rs`
- [x] 16.3 实现 `OracleDriver` 结构体（基于 JdbcBridge）
- [x] 16.4 实现 `DatabaseDriver` trait for OracleDriver
- [x] 16.5 实现 Oracle 连接配置
- [x] 16.6 实现 Oracle 连接功能
- [x] 16.7 实现 Oracle 查询执行
- [x] 16.8 实现 Oracle 结果集解析
- [x] 16.9 实现 Oracle 连接测试
- [x] 16.10 添加单元测试
- [x] 16.11 注册 Oracle 驱动到 DriverManager

### 17. 文件读写基础

- [x] 14.1 添加 `calamine` 依赖到 Cargo.toml（Excel 读取）
- [x] 14.2 添加 `rust_xlsxwriter` 依赖到 Cargo.toml（Excel 写入）
- [x] 14.3 添加 `csv` 依赖到 Cargo.toml（CSV 处理）
- [x] 14.4 添加 `encoding_rs` 依赖到 Cargo.toml（编码支持）
- [x] 14.5 创建 `src-tauri/src/fileio/` 目录
- [x] 14.6 创建 `src-tauri/src/fileio/mod.rs`
- [x] 14.7 定义 `FileReader` trait
- [x] 14.8 定义 `FileWriter` trait
- [x] 14.9 定义 `FileIOError` 枚举

### 18. Excel 读写实现（配合 Hive，优先级高）

- [x] 15.1 创建 `src-tauri/src/fileio/excel/` 目录
- [x] 15.2 创建 `src-tauri/src/fileio/excel/mod.rs`
- [x] 15.3 实现 `ExcelReader` 结构体
- [x] 15.4 实现 `FileReader` trait for ExcelReader
- [x] 15.5 实现 Excel 文件打开（.xls 和 .xlsx）
- [x] 15.6 实现 Sheet 读取
- [x] 15.7 实现行/列数据读取
- [x] 15.8 支持 Sheet 名称选择
- [x] 15.9 实现 `ExcelWriter` 结构体
- [x] 15.10 实现 `FileWriter` trait for ExcelWriter
- [x] 15.11 实现 Excel 文件写入（.xlsx 格式）
- [x] 15.12 实现 Sheet 写入
- [ ] 15.13 实现样式设置（可选）
- [x] 15.14 添加单元测试
- [ ] 15.15 测试大文件读取

### 19. CSV 读写实现

- [x] 16.1 创建 `src-tauri/src/fileio/csv/` 目录
- [x] 16.2 创建 `src-tauri/src/fileio/csv/mod.rs`
- [x] 16.3 实现 `CsvReader` 结构体
- [x] 16.4 实现 `FileReader` trait for CsvReader
- [x] 16.5 实现 CSV 文件读取
- [x] 16.6 支持自定义分隔符
- [x] 16.7 支持多种编码（UTF-8, GBK 等）
- [x] 16.8 支持表头处理
- [x] 16.9 实现 `CsvWriter` 结构体
- [x] 16.10 实现 `FileWriter` trait for CsvWriter
- [x] 16.11 实现 CSV 文件写入
- [x] 16.12 支持自定义分隔符
- [x] 16.13 支持表头写入
- [x] 16.14 添加单元测试
- [ ] 16.15 测试大文件读写

### 20. 数据源管理器实现

- [x] 17.1 创建 `src-tauri/src/datasource/` 目录
- [x] 17.2 创建 `src-tauri/src/datasource/mod.rs`
- [x] 17.3 定义 `DataSource` 结构体
- [x] 17.4 定义 `DataSourceType` 枚举
- [x] 17.5 定义 `DatabaseConfig` 结构体
- [x] 17.6 定义 `FileConfig` 结构体
- [x] 17.7 创建 `DataSourceManager` 结构体
- [x] 17.8 实现 `DataSourceManager::new()` 方法
- [x] 17.9 实现 `DataSourceManager::create()` 方法
- [x] 17.10 实现 `DataSourceManager::update()` 方法
- [x] 17.11 实现 `DataSourceManager::delete()` 方法
- [x] 17.12 实现 `DataSourceManager::get()` 方法
- [x] 17.13 实现 `DataSourceManager::list()` 方法
- [x] 17.14 实现数据源连接测试功能
- [x] 17.15 实现 `test_connection()` 方法
- [x] 17.16 集成驱动管理器
- [x] 17.17 添加单元测试

### 21. 数据源管理 API

- [x] 18.1 实现 `create_data_source` Tauri 命令
- [x] 18.2 实现 `update_data_source` Tauri 命令
- [x] 18.3 实现 `delete_data_source` Tauri 命令
- [x] 18.4 实现 `get_data_source` Tauri 命令
- [x] 18.5 实现 `list_data_sources` Tauri 命令
- [x] 18.6 实现 `test_connection` Tauri 命令
- [x] 18.7 实现 `set_default_data_source` Tauri 命令
- [x] 18.8 更新 `src-tauri/src/commands/mod.rs`
- [x] 18.9 在 `src-tauri/src/main.rs` 中注册所有命令
- [x] 18.10 更新 `src/utils/tauri.ts` 添加数据源 API
- [x] 18.11 添加 TypeScript 类型定义
- [ ] 18.12 测试所有数据源 API

### 22. 数据源管理前端 Store

- [x] 19.1 创建 `src/stores/dataSourceStore.ts`
- [x] 19.2 定义 `DataSourceState` 接口
- [x] 19.3 定义 `DataSource` TypeScript 接口
- [x] 19.4 定义 `DataSourceConfig` TypeScript 接口
- [x] 19.5 实现 `dataSourceStore`（使用 Zustand）
- [x] 19.6 实现 `fetchDataSources()` action
- [x] 19.7 实现 `createDataSource()` action
- [x] 19.8 实现 `updateDataSource()` action
- [x] 19.9 实现 `deleteDataSource()` action
- [x] 19.10 实现 `testConnection()` action
- [x] 19.11 实现 `setDefaultDataSource()` action
- [x] 19.12 更新 `src/stores/index.ts`

### 23. 阶段三集成测试

- [x] 20.1 测试 MySQL 数据源连接
- [x] 20.2 测试 TiDB 数据源连接
- [ ] 20.3 测试 Excel 文件读取
- [ ] 20.4 测试 Excel 文件写入
- [ ] 20.5 测试 CSV 文件读取
- [ ] 20.6 测试 CSV 文件写入
- [x] 20.7 测试数据源 CRUD 操作
- [x] 20.8 测试连接测试功能
- [ ] 20.9 运行所有单元测试
- [x] 20.10 运行 ESLint 检查
- [x] 20.11 运行 Prettier 格式化
- [x] 20.12 运行 TypeScript 编译检查
- [x] 20.13 运行 Rust 编译检查
- [ ] 20.14 测试应用启动和数据源加载

---

## 24. 文档与清理

- [ ] 21.1 更新 README.md 添加配置管理说明
- [ ] 21.2 更新 README.md 添加日志系统说明
- [ ] 21.3 更新 README.md 添加数据库驱动说明
- [ ] 21.4 更新 README.md 添加文件读写说明
- [ ] 21.5 添加 API 文档注释
- [ ] 21.6 清理临时文件和测试代码
- [ ] 21.7 优化代码结构
- [ ] 21.8 验证所有功能正常

## 25. 最终验证

- [ ] 22.1 运行 `npm run tauri dev` 验证应用启动
- [ ] 22.2 验证配置文件正常读写
- [ ] 22.3 验证加密/解密功能
- [ ] 22.4 验证日志系统正常工作
- [x] 22.5 验证 MySQL 数据源可以连接
- [x] 22.6 验证 TiDB 数据源可以连接
- [ ] 22.7 验证 Excel 文件可以读写
- [ ] 22.8 验证 CSV 文件可以读写
- [ ] 22.9 验证数据源管理功能
- [ ] 22.10 运行所有测试并通过
- [ ] 22.11 检查代码质量（ESLint, Prettier）
- [ ] 22.12 准备提交代码
