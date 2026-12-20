# 功能规格 · AI Coding 基线与桌面项目初始化

**编号** 001-desktop-bootstrap · **日期** 2026-12-20

## 用户场景与验收

### US1 · AI 开发者接手项目（P1）
AI 开发者获取仓库后，可依据 `AGENTS.md`、项目章程与 Spec Kit 工作流独立完成需求、计划、实现与验证，不依赖人工记忆或本机路径。

- FR-001 仓库提供 `.specify/` 脚本、模板、章程、工作流与 `.agents/skills/speckit-*`、`ponytail` 技能，命令中不包含特定机器的绝对路径。
- FR-002 `AGENTS.md` 说明代码边界、mise 用法、最新版本约束、验证命令与发布方式。
- FR-003 `specs/` 按编号记录项目基线、核心功能、跨平台支持与发布流程的规格、计划与任务，并在验证后更新状态。

### US2 · 一条命令准备与启动（P1）
开发者使用 mise 安装固定版本的 Node.js、pnpm、Python 与 Rust，并用统一任务完成安装、开发、检查、测试与构建。

- FR-004 `mise.toml` 固定 latest 稳定版工具链，提供 `setup/dev/web/fmt/check/test/test-ui/build/bundle-*/verify-package-*/clean` 等任务。
- FR-005 `mise.toml` 与 `.cargo/config.toml` 配置国内镜像；GitHub Actions 上自动切回上游源，不修改用户全局配置。
- FR-006 环境变量集中在 `mise.toml` 与 `.env` 中管理，缺少 `.env` 时仍有合理默认值。
- FR-007 `pnpm install --frozen-lockfile` 可完成全新安装，`pnpm dev` 在浏览器中显示预览模式，`pnpm tauri dev` 可启动桌面窗口。

### US3 · 技术栈保持最新（P1）
项目依赖始终升级到可用的 latest 稳定版，并在升级后通过检查与构建。

- FR-008 前端使用 Vue 3、TypeScript、Vite、Tailwind CSS 4、shadcn-vue/reka-ui 组件源码与 pnpm 锁文件，依赖为 latest 稳定版。
- FR-009 后端使用 Tauri 2、Rust edition 2024、SeaORM/SQLite 与相关官方插件，依赖为 latest 稳定版。
- FR-010 移除未使用依赖、死代码与过期配置；构建与检查命令给出可操作的结果。

## 范围与成功标准
在 Windows 上完成 `mise run setup`、`check`、`test`、`test-ui` 与前端/桌面构建，保留 Linux 与 macOS 的构建路径。需要更新的依赖以 npm/crates.io 查询到的稳定版为准；遇到上游不兼容时记录原因并在验证记录中说明。

## 不目标
- 不迁移到 React 或其他前端框架，保留现有 Vue 组件实现。
- 不实现跨平台交叉编译：每个平台由对应 GitHub Runner 原生构建。
