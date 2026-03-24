# 数据导出工具 (Data Export Tool)

一个基于 Rust + Tauri + React 的 Windows 桌面端数据导出工具。

## 技术栈

- **后端**: Rust + Tauri 2.x
- **前端**: React 18 + TypeScript + Vite
- **UI组件库**: Ant Design
- **状态管理**: Zustand
- **代码规范**: ESLint + Prettier

## 开发环境搭建

### 前置要求

- Node.js 18+
- Rust 1.70+
- Windows 10+
- **Java 8+** (Hive/Oracle 数据源需要)
  - 需配置 `JAVA_HOME` 环境变量
  - 下载地址: https://adoptium.net/ 或 https://www.oracle.com/java/

### 安装依赖

```bash
npm install
```

### 配置 JDBC 驱动（Hive/Oracle 数据源）

如需使用 Hive 或 Oracle 数据源，请按以下步骤配置：

1. **下载 JDBC 驱动**
   - **Hive**: 下载 Hive JDBC 驱动（如 `hive-jdbc-*.jar`）
   - **Oracle**: 下载 Oracle JDBC 驱动（如 `ojdbc8.jar`）

2. **放置驱动文件**
   - 在项目根目录创建 `lib/` 目录（如不存在）
   - 将下载的 `.jar` 文件放入 `lib/` 目录

3. **目录结构示例**
   ```
   data_export/
   ├── lib/
   │   ├── hive-jdbc-3.1.2.jar
   │   ├── ojdbc8.jar
   │   └── ... (其他依赖 jar)
   ├── src/
   └── src-tauri/
   ```

4. **验证配置**
   - 确保已设置 `JAVA_HOME` 环境变量
   - 运行应用后，在数据源配置中测试连接

### 开发模式

启动 Tauri 开发服务器（支持热重载）：

```bash
npm run tauri dev
```

### 构建

构建前端：

```bash
npm run build
```

构建 Tauri 应用：

```bash
npm run tauri build
```

### 代码检查和格式化

运行 ESLint 检查：

```bash
npm run lint
```

格式化代码：

```bash
npm run format
```

## 项目结构

```
data_export/
├── src/                    # 前端源代码
│   ├── components/         # React 组件
│   │   ├── Common/         # 通用组件
│   │   ├── DataSource/     # 数据源相关组件
│   │   ├── SqlInput/       # SQL 输入相关组件
│   │   └── Export/         # 导出相关组件
│   ├── pages/              # 页面组件
│   ├── hooks/              # 自定义 Hooks
│   ├── stores/             # Zustand 状态管理
│   ├── types/              # TypeScript 类型定义
│   ├── utils/              # 工具函数
│   ├── constants/          # 常量定义
│   └── styles/             # 全局样式
├── src-tauri/              # 后端 Rust 代码
│   ├── src/
│   │   ├── commands/       # Tauri 命令
│   │   ├── models/         # 数据模型
│   │   ├── services/       # 业务逻辑服务
│   │   └── utils/          # 工具函数
│   └── tauri.conf.json     # Tauri 配置
├── doc/                    # 项目文档
└── openspec/               # OpenSpec 变更管理
```

## 添加新的 Tauri 命令

1. 在 `src-tauri/src/commands/` 中创建命令文件
2. 使用 `#[tauri::command]` 宏定义命令
3. 在 `src-tauri/src/commands/mod.rs` 中导出命令
4. 在 `src-tauri/src/main.rs` 中注册命令

示例：

```rust
// src-tauri/src/commands/example.rs
#[tauri::command]
pub fn my_command(param: String) -> Result<String, String> {
    Ok(format!("Received: {}", param))
}
```

## 创建新的 Zustand Store

1. 在 `src/stores/` 中创建 store 文件
2. 使用 `create()` 函数创建 store
3. 定义状态和 actions
4. 在 `src/stores/index.ts` 中导出

示例：

```typescript
// src/stores/myStore.ts
import { create } from "zustand";

interface MyStore {
  count: number;
  increment: () => void;
  decrement: () => void;
}

export const useMyStore = create<MyStore>((set) => ({
  count: 0,
  increment: () => set((state) => ({ count: state.count + 1 })),
  decrement: () => set((state) => ({ count: state.count - 1 })),
}));
```

## 开发规范

### 代码风格

- 使用 2 空格缩进
- 使用单引号
- 使用分号
- 遵循 Airbnb Style Guide

### Git 提交信息

使用语义化提交信息：

```
<type>(<scope>): <subject>

<body>

<footer>
```

类型：
- `feat`: 新功能
- `fix`: 修复bug
- `docs`: 文档更新
- `style`: 代码格式调整
- `refactor`: 重构
- `test`: 测试相关
- `chore`: 构建/工具链相关

## 常见问题

### Q: 如何处理 Tauri 命令错误？

A: 所有命令都返回 `Result<T, String>`，使用 `?` 操作符传播错误。

### Q: 如何在前端监听后端事件？

A: 使用 `listen()` 函数监听事件：

```typescript
import { listen } from "@tauri-apps/api/event";

await listen("event-name", (event) => {
  console.log(event.payload);
});
```

### Q: 热重载不工作？

A: 确保运行 `npm run tauri dev` 而不是 `npm run dev`。

## 许可证

MIT

## 联系方式

如有问题，请提交 Issue。
