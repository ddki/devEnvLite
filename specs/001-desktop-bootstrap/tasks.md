# 任务 · AI Coding 基线与桌面项目初始化

- [X] T001 复制并改造 `.specify/` 与 `.agents/skills/`，移除本机绝对路径，编写项目章程、`AGENTS.md` 与规格目录。
- [X] T002 新增 `mise.toml` 与 `.cargo/config.toml`，配置 latest 工具链、国内镜像、环境变量与常用任务。
- [X] T003 升级 `package.json` 与 pnpm 锁文件到 latest 依赖，移除未使用依赖与旧发布/提交工具。
- [X] T004 升级 `src-tauri/Cargo.toml`、迁移 crate 与 `Cargo.lock` 到 latest 依赖，启用 Rust edition 2024。
- [X] T005 更新 Biome、TypeScript、Vite、Tailwind 配置并移除过期配置文件与死代码。
- [X] T006 运行 `mise run setup/check/test/build`，修复类型、格式、Clippy 与构建问题。

## 验证记录

- 工具链：Node.js 26.15.1、pnpm 12.30.1、Python 3.15.3、Rust 1.100.1（`mise ls` 核对），版本锁定在 `mise.toml`；`mise run setup` 使用 `--frozen-lockfile` 通过。
- 前端依赖：Vue 3.5.48、Vite 8.4.4、@vitejs/plugin-vue 6.1.2、Tailwind CSS 4.3.5、reka-ui 2.12.0、`@lucide/vue` 1.94.0、vue-i18n 11.5.2、@intlify/unplugin-vue-i18n 11.2.10、tailwind-merge 3.7.3、Biome 2.6.11、Vitest 5.1.2（`pnpm install` 锁文件解析，`pnpm outdated` 仅剩 TypeScript 兼容项）。
- TypeScript 升级差异：npm latest 为 7.1.2，但 `vue-tsc` 依赖的 `@volar/typescript` 要求 `typescript <7`，存在 peer 冲突；按当前兼容的最新稳定版使用 TypeScript 6.0.3，其余依赖均为 latest。（`lucide-vue-next` 已弃用，改用官方替代包 `@lucide/vue`。）
- Rust 依赖：tauri 2.13.1、tauri-build 2.8.1、官方插件 latest、sea-orm/sea-orm-migration 2.0.4、reqwest 0.13.5（rustls）、ulid 3.0.0、winreg 0.56.0、tokio 1.54.2、async-trait 0.1.92（`cargo metadata`/`Cargo.lock`，crates.io 最新稳定版核对无遗漏）。
- 验证：`mise run check`（vue-tsc、Biome、cargo fmt --check、Clippy `-D warnings`）通过；`mise run test`（Rust 15 项测试）通过；`mise run test-ui`（Vitest 7 项测试）通过；`pnpm run build` 生产构建通过；Windows 发布构建与打包见 004。
- 未验证项：Linux/macOS 原生编译与打包需由 GitHub Actions 首次运行确认。
