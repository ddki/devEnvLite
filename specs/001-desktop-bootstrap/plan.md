# 实施计划 · AI Coding 基线与桌面项目初始化

[规格](spec.md) · [任务](tasks.md) · [开发指南](../../README.md)

## 技术选择

- 保留现有技术栈：Tauri 2 + Rust + Vue 3 + TypeScript + Vite + Tailwind CSS 4 + shadcn-vue（reka-ui）。该栈与现有界面代码一致，桌面体积小、跨平台路径清晰，优于为重构而更换框架。
- 工具链由 mise 管理：Node.js 26.15.1、pnpm 12.30.1、Python 3.15.3、Rust 1.100.1（查询时的 latest 稳定版）。pnpm 版本同时写入 `package.json` 的 `packageManager` 与 `devEngines`。
- 前端依赖升级到 npm latest：vue、vite、@vitejs/plugin-vue、typescript、vue-tsc、tailwindcss、@tailwindcss/vite、reka-ui、lucide-vue-next、vue-i18n、@intlify/unplugin-vue-i18n、@tauri-apps/* 等；移除未使用的 radix-vue、release-it/commitizen 交互工具与旧 lint 依赖。
- 后端依赖升级到 crates.io latest：tauri、tauri-build、官方插件、SeaORM、tokio、reqwest、ulid、chrono、winreg 等；删除未引用的 `command-backup.rs` 与冗余旧配置。
- 镜像配置参考 `application-proxy`：mise `settings.url_replacements`、node 镜像、`PNPM_CONFIG_REGISTRY`、`RUSTUP_DIST_SERVER`、`PIP_INDEX_URL` 与 `.cargo/config.toml` 的 rsproxy 稀疏索引；CI 构建副本移除镜像配置使用上游源。

## 调用关系与数据

`src/main.ts → App.vue → views/config、views/environment → src-tauri/src/command/* → service/model → SQLite`。

`src-tauri/src/lib.rs` 在 setup 阶段同步完成插件注册、设置加载与数据库迁移并管理 `AppState`，避免前端首次调用时状态尚未就绪。设置保存在 Tauri store 的 `settings.json`，业务数据保存在 `dataDir/db.sqlite`。

## 章程检查与验证

- 规格驱动：本目录记录基线需求与验收。
- 职责明确：界面只通过 Tauri 命令访问后端；业务逻辑可在 Rust 测试中独立验证。
- 可复现交付：所有检查与构建命令集中到 mise 任务；保留两个锁文件。
- 验证：Windows 本机执行 `mise run check`、`test`、`test-ui`、`build`、`bundle-windows`；Linux/macOS 由 CI 验证。
