# 任务 · macOS 完整适配

- [X] T001 扩展 POSIX 环境文件解析与导出格式并补充单元测试。
- [X] T002 新增 macOS 纯逻辑辅助模块（受管块、脚本、plist、AppleScript、校验）及单元测试。
- [X] T003 实现 macOS 用户/系统环境变量读写、批量写入、提权安装与 launchctl 同步。
- [X] T004 为环境变量 trait 增加批量写入并改造应用/恢复命令与平台能力声明。
- [X] T005 适配 macOS 桌面生命周期（Dock 重开、托盘菜单、ad-hoc 签名与打包校验）。
- [X] T006 前端更新失败提示与中英文案。
- [X] T007 更新章程、规格、README、CHANGELOG 与版本号。
- [X] T008 本地检查、测试、构建通过后提交并发布新版本，回复 macOS issue。

## 验证记录

- 本机 Windows（2026-12-20）：`mise run check`（vue-tsc、Biome、cargo fmt、Clippy `-D warnings`）通过；`mise run test` 通过（`environment_vars` 20 项单测与 11 项集成测试）；`mise run test-ui` 7 项通过；`mise run build` 通过；`scripts/package-macos.sh`、`scripts/package-linux.sh` 通过 `bash -n` 语法检查。
- macOS 平台实现（`macos.rs`）及打包签名、launchctl、shell 引用块、管理员授权弹窗、Dock 重开等运行行为未能在本机 Windows 执行，由 GitHub Actions macOS arm64/x86_64 原生构建、检查、测试、`codesign --verify` 打包校验与后续真机验证确认。
- Linux 保持原有 `environment.d` 与 `/etc/environment` 行为，CI 原生运行检查与打包校验。
- GitHub Actions `Release`（run `50663354243`，tag `v0.3.0`）：Windows、Linux、macOS arm64、macOS x86_64 构建任务与 publish 全部成功；macOS 原生 `check`、`test`（20 项单测）与 `codesign --verify --deep --strict` 打包校验通过，`latest.json` 包含 4 个平台更新条目。
