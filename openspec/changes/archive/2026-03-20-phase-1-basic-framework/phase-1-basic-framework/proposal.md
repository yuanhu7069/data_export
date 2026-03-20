## Why

项目需要建立一个稳固的基础框架来支撑后续所有功能模块的开发。当前项目已初始化但缺乏完整的开发环境和架构基础，无法支持数据源配置、SQL输入、数据导出等核心功能的开发。现在建立基础框架可以为整个10周的开发周期提供稳定的技术底座。

## What Changes

- 初始化完整的Tauri + React项目结构
- 配置Rust后端依赖（tokio、serde、thiserror等基础库）
- 配置React前端技术栈（React 18、TypeScript、Vite、Ant Design）
- 搭建前端路由系统和基础页面结构
- 配置前端开发工具链（ESLint、Prettier）
- 实现Tauri IPC基础通信机制（前后端命令调用示例）
- 搭建前端状态管理架构（Zustand）
- 创建项目基础目录结构（components、hooks、stores、utils等）
- 配置开发环境的热重载和调试功能

## Capabilities

### New Capabilities
- `tauri-react-framework`: 提供Tauri + React的基础开发框架，包括项目结构、配置文件、构建系统和开发环境
- `ipc-communication`: 实现前后端的基础IPC通信机制，提供命令调用和事件传递的基础能力
- `state-management`: 提供基于Zustand的状态管理架构，为后续功能模块提供全局状态管理基础

### Modified Capabilities
（无）

## Impact

**代码影响**:
- 创建新的前端项目结构，包含src/目录下的完整组织结构
- 添加Rust后端基础代码（main.rs、lib.rs、commands模块）
- 添加前端配置文件（vite.config.ts、tsconfig.json、.eslintrc等）
- 添加Rust配置文件（Cargo.toml、tauri.conf.json等）

**依赖影响**:
- 新增Rust依赖：tokio、serde、serde_json、thiserror、anyhow、tauri
- 新增前端依赖：react、react-dom、@tauri-apps/api、antd、zustand
- 新增开发依赖：vite、typescript、eslint、prettier、@typescript-eslint

**系统影响**:
- 建立Windows桌面应用的基础框架
- 配置前后端通信通道
- 提供开发和构建命令
- 支持热重载开发模式
