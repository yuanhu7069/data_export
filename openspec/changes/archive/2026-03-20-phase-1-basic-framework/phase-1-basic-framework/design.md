## Context

**当前状态**：
- 项目已初始化为Rust + Tauri项目，仅有基础的Cargo.toml和空的src目录
- 缺乏完整的前端技术栈配置（React、TypeScript、构建工具等）
- 没有前后端通信机制（IPC）
- 没有状态管理方案
- 没有代码规范工具（ESLint、Prettier）

**项目背景**：
根据《数据导出工具需求说明文档》和《架构设计文档》，项目需要开发一个Windows桌面端数据导出工具，采用Rust + Tauri + React技术栈。项目计划为期10周，第一阶段（Week 1-2）需要完成基础框架搭建。

**约束条件**：
- 必须使用Tauri 1.x或2.x版本（最新稳定版）
- 必须使用React 18和TypeScript
- 必须使用Ant Design作为UI组件库
- 必须支持Windows 10及以上系统
- 开发环境需要支持热重载
- 前端构建时间应该快速（开发体验）
- 最终打包体积应该尽可能小

**利益相关者**：
- 开发团队：需要清晰的代码结构和良好的开发体验
- 用户：需要稳定、高性能的桌面应用

## Goals / Non-Goals

**Goals：**
- 建立可运行的Tauri + React开发框架，支持热重载开发
- 配置完整的前端开发环境（TypeScript、ESLint、Prettier）
- 实现基础的前后端IPC通信机制（至少一个示例命令）
- 搭建基于Zustand的状态管理架构，创建一个示例store
- 创建标准化的项目目录结构，为后续开发提供清晰的组织方式
- 配置开发和构建脚本，确保开发流程顺畅
- 确保所有配置文件版本兼容性，避免构建失败

**Non-Goals：**
- 不实现具体业务功能（数据源管理、SQL输入、导出等）
- 不进行UI界面设计（仅提供基础页面框架）
- 不集成数据库驱动和文件读写库（这些在后续阶段）
- 不实现复杂的路由系统（初期使用单页面，后续可扩展）
- 不配置CI/CD流程（在打包阶段配置）

## Decisions

### 1. Tauri版本选择

**决策**：使用Tauri 2.x最新稳定版本

**理由**：
- Tauri 2.x是当前主流稳定版本，文档完善，社区活跃
- 相比1.x，2.x提供了更好的TypeScript支持和API改进
- 2.x支持最新的Rust工具链和React生态
- 长期维护，适合新项目

**替代方案考虑**：
- Tauri 1.x：旧版本，即将停止维护，API不够现代化
- Tauri 3.x（如有）：可能不稳定，风险较高

### 2. 前端构建工具选择

**决策**：使用Vite作为前端构建工具

**理由**：
- Vite基于ESM，开发时使用原生ESM，启动速度极快
- 热更新（HMR）效率高，开发体验好
- 官方支持TypeScript和React
- 生态成熟，插件丰富
- 与Tauri集成简单，有官方指导

**替代方案考虑**：
- Webpack：功能强大但配置复杂，开发启动慢
- Parcel：配置简单但灵活性不如Vite
- Rollup：适合库开发，不太适合应用开发

### 3. 前端状态管理方案

**决策**：使用Zustand进行全局状态管理

**理由**：
- 轻量级（约1KB），对包体积影响小
- API简单直观，学习成本低
- 无需Provider包裹，使用方便
- 支持TypeScript类型推断
- 支持中间件（持久化、日志等）
- 适合Tauri应用的场景（不需要复杂的Redux生态）

**替代方案考虑**：
- Redux Toolkit：功能强大但过于复杂，对于当前项目需求过重
- Jotai：原子状态管理，概念较新，团队学习成本可能较高
- React Context：适合小范围状态，不适合全局状态管理，性能较差
- MobX：响应式编程，概念与React不够一致

### 4. TypeScript配置策略

**决策**：使用strict模式，启用所有严格类型检查

**理由**：
- 在开发阶段尽早发现类型错误，减少运行时问题
- 提供更好的IDE自动补全和重构支持
- 适合长期维护的大型项目
- 虽然初期开发可能需要处理更多类型错误，但长期收益更大

**配置项**：
- strict: true
- noImplicitAny: true
- strictNullChecks: true
- strictFunctionTypes: true
- noUnusedLocals: true
- noUnusedParameters: true

### 5. 代码规范工具链

**决策**：使用ESLint + Prettier组合，配置Airbnb Style Guide

**理由**：
- ESLint：检查代码质量和潜在错误，支持React和TypeScript
- Prettier：统一代码格式，自动格式化
- Airbnb Style Guide：业界广泛认可的React代码规范
- 二者结合可以同时保证代码质量和格式一致性

**配置**：
- ESLint: 使用@typescript-eslint和eslint-plugin-react
- Prettier: 2空格缩进，单引号，分号
- 集成到Git hooks（可选，后续阶段）

### 6. 前后端通信机制

**决策**：使用Tauri的invoke/emit机制实现命令式和事件式通信

**理由**：
- Tauri原生支持，性能好
- TypeScript类型安全，通过tauri.conf.json自动生成类型定义
- 支持同步和异步调用
- 事件机制支持进度回调等场景

**实现策略**：
- 创建示例命令：`hello_world`作为前后端通信的验证
- 创建示例事件：`progress-update`演示事件传递
- 将命令模块化：`src-tauri/src/commands/`目录下按功能划分

### 7. 项目目录结构

**决策**：采用清晰的分层结构，按功能模块组织代码

**前端结构**：
```
src/
├── main.tsx              # 应用入口
├── App.tsx               # 根组件
├── styles/               # 全局样式
├── components/           # 可复用组件
│   ├── DataSource/       # 数据源相关组件
│   ├── SqlInput/         # SQL输入相关组件
│   ├── Export/           # 导出相关组件
│   └── Common/           # 通用组件
├── pages/                # 页面组件
├── hooks/                # 自定义Hooks
├── stores/               # Zustand stores
├── types/                # TypeScript类型定义
├── utils/                # 工具函数
└── constants/            # 常量定义
```

**后端结构**：
```
src-tauri/src/
├── main.rs               # 主入口
├── lib.rs                # 库入口
├── commands/             # Tauri命令
│   └── mod.rs
├── models/               # 数据模型
├── services/             # 业务逻辑服务
└── utils/                # 工具函数
```

**理由**：
- 按功能划分，便于查找和维护
- 组件、页面、hooks、stores职责清晰
- 后端同样按模块组织，便于扩展

### 8. 开发环境配置

**决策**：配置npm scripts，提供统一的开发、构建、测试命令

**命令**：
- `npm run dev`: 启动开发服务器（热重载）
- `npm run build`: 构建生产版本
- `npm run tauri dev`: 启动Tauri开发模式
- `npm run tauri build`: 构建Tauri应用
- `npm run lint`: 运行ESLint检查
- `npm run format`: 运行Prettier格式化

## Risks / Trade-offs

**风险1：Tauri和前端依赖版本兼容性问题**
→ 风险：Tauri 2.x与某些React库可能存在兼容性问题
→ 缓解措施：使用官方文档推荐的依赖版本，在创建项目时使用`npm create tauri-app`脚手架，然后在此基础上修改

**风险2：TypeScript strict模式初期开发效率低**
→ 风险：启用严格类型检查可能导致初期需要大量时间处理类型错误
→ 缓解措施：这是短期成本，长期收益大于短期成本；团队可以先处理核心类型，逐步完善

**风险3：Vite与Tauri集成配置复杂**
→ 风险：Vite的配置可能与Tauri的要求有冲突
→ 缓解措施：参考Tauri官方Vite配置示例，复制初始配置后再按需调整

**风险4：Zustand状态管理在大规模应用中可能不够用**
→ 风险：如果后续应用变得非常复杂，Zustand可能无法满足所有需求
→ 缓解措施：Zustand支持中间件和分片，可以扩展；如果确实不够用，可以逐步迁移到Redux Toolkit

**风险5：开发工具配置过多，新手上手困难**
→ 风险：ESLint、Prettier、TypeScript等配置复杂，新团队成员可能需要时间适应
→ 缓解措施：提供详细的README说明开发环境搭建步骤；使用统一的IDE配置（VSCode settings.json）

**权衡1：严格模式 vs 开发效率**
→ 严格模式会降低初期开发速度，但能提高代码质量和可维护性
→ 决策：采用严格模式，接受初期效率损失

**权衡2：Zustand vs Redux Toolkit**
→ Zustand轻量简单但功能有限，Redux Toolkit功能强大但复杂
→ 决策：选择Zustand，当前项目需求用Zustand足够

**权衡3：单页面 vs 多页面路由**
→ 初期单页面简单，多页面路由需要配置复杂
→ 决策：初期使用单页面，后续按需添加路由（如react-router-dom）

## Migration Plan

**阶段1：脚手架创建（1天）**
1. 使用`npm create tauri-app`创建基础项目
2. 选择React + TypeScript + Vite模板
3. 验证项目可以正常运行

**阶段2：依赖配置（1天）**
1. 更新package.json，添加所需的React依赖
2. 更新Cargo.toml，添加所需的Rust依赖
3. 运行`npm install`和`cargo check`验证依赖安装成功

**阶段3：配置文件设置（1天）**
1. 配置tsconfig.json（启用strict模式）
2. 配置vite.config.ts
3. 配置.eslintrc.js和.prettierrc
4. 配置tauri.conf.json

**阶段4：目录结构创建（0.5天）**
1. 创建前端目录结构（components、pages、hooks、stores等）
2. 创建后端目录结构（commands、models、services等）
3. 创建基础文件（index.ts、mod.rs等）

**阶段5：基础代码实现（1.5天）**
1. 实现示例Tauri命令（hello_world）
2. 创建示例Zustand store
3. 创建基础React组件（App、Layout等）
4. 实现IPC通信示例
5. 验证热重载功能

**阶段6：文档和验证（0.5天）**
1. 更新README.md，说明开发环境搭建
2. 编写基础使用示例
3. 验证所有功能正常运行
4. 准备提交到代码仓库

**回滚策略**：
- 每个阶段完成后再进行下一步，遇到问题可以回退到上一个稳定状态
- 使用Git分支管理，每个阶段创建一个commit，便于回滚
- 保留初始脚手架的备份，如果配置问题严重可以重新开始

## Open Questions

1. **问**：是否需要集成额外的UI组件库？
   **说明**：Ant Design功能全面但体积较大，是否考虑使用更轻量的方案（如Ant Design Mobile或其他组件库）？
   **影响**：影响最终打包体积和加载性能
   **决策时机**：在后续UI开发阶段评估，当前阶段使用Ant Design标准版

2. **问**：是否需要在当前阶段配置环境变量管理？
   **说明**：如dotenv或类似的配置管理方案
   **影响**：开发便利性，但增加配置复杂度
   **决策时机**：在需要使用环境变量时再配置（如API密钥、环境切换等）

3. **问**：是否需要配置单元测试框架？
   **说明**：Jest或Vitest，以及测试覆盖率工具
   **影响**：提高代码质量，但增加开发时间
   **决策时机**：在测试阶段配置，当前阶段暂不配置

4. **问**：是否需要在当前阶段配置日志系统？
   **说明**：如fern（Rust）或console日志增强
   **影响**：调试便利性，但增加配置复杂度
   **决策时机**：在阶段二（配置管理模块）统一配置日志系统
