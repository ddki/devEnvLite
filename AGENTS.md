# DevEnvLite 协作指南

本项目此后完全使用 AI Coding 方式开发。使用中文描述需求、计划与验证结果。开始改动前先读 [项目章程](.specify/memory/constitution.md) 与对应的 `specs/<编号>-<主题>/`。

## 工作方式

- 使用仓库内的 Spec Kit 工作流。先确定验收场景，再编写计划和任务，按实际验证结果更新任务状态；技能位于 `.agents/skills/speckit-*` 与 `.agents/skills/ponytail`。
- 工具版本、常用命令、环境变量和国内镜像统一由 `mise.toml` 管理。执行任务用 `mise run <task>`，执行工具用 `mise exec -- <tool>`，不要手写与 `mise.toml` 冲突的版本号。
- 所有技术栈依赖始终升级到 latest 稳定版；升级后必须实际运行检查、测试和构建。新增依赖前先确认现有能力无法满足需求。
- 前端统一使用 pnpm，仓库保留 `pnpm-lock.yaml` 与 `src-tauri/Cargo.lock`。不要混用 npm/yarn，也不要在提交中移除锁文件。
- 版本发布采用标签驱动：推送稳定版标签 `vX.Y.Z` 后由 GitHub Actions 跨平台构建、校验并发布，同时生成自动更新清单。不要在本地手工上传发布资产。

## 代码边界

- 界面与交互在 `src/`（Vue 3 + TypeScript + Tailwind CSS 4 + shadcn-vue / reka-ui）。优先复用 `src/components/ui/` 组件；对 Tauri 的调用集中封装，并保留浏览器预览路径（`isTauri()`）。
- Tauri 命令在 `src-tauri/src/command/` 实现并在 `src-tauri/src/lib.rs` 注册；命令只负责参数校验、平台集成和错误转换。
- 可独立测试的业务逻辑放在 `src-tauri/src/service/`、`src-tauri/src/model/` 与 `src-tauri/src/environment_vars/`，避免依赖 WebView。数据库使用 SeaORM + SQLite，迁移位于 `src-tauri/migration/`。
- 平台差异集中在 `src-tauri/src/environment_vars/`。Windows 使用注册表；Linux 使用 `environment.d` 与 `/etc/environment`；macOS 的系统环境变量修改不受支持，界面必须明确提示而不是崩溃。
- 移除死代码与未使用依赖；不要保留 `todo!()`、`unwrap()` 式的启动/命令路径。

## 验证

- 提交前运行 `mise run check`、`mise run test`、`mise run test-ui`。
- 改动构建配置、窗口、Tauri 配置或发布脚本时，再运行 `mise run build` 与对应平台的打包任务（`bundle-windows` / `bundle-linux` / `bundle-macos` 及 `verify-package*`）。
- 报告实际测试过的平台与未验证项；本机无法验证的 Linux/macOS 构建与打包以 CI 结果为准。
