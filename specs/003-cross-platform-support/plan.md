# 实施计划 · 跨平台支持与环境变量能力边界

[规格](spec.md) · [任务](tasks.md) · [开发指南](../../README.md)

## 环境变量层

- `src-tauri/src/environment_vars/mod.rs`：按 `#[cfg(target_os = "...")]` 条件导出 `windows`、`linux`、`macos` 实现；把排序算法与平台能力查询集中到公共层。
- `windows.rs`：修复 `remove_key` 使用 `delete_value`；保留注册表读写与 `;` 排序逻辑；系统范围权限错误转为可读信息。
- `linux.rs`：新增 `environment.d` 解析/写回与 `/etc/environment` 读写；纯函数 `parse_env_file`、`apply_env_updates`、`sort_value_with` 可跨平台单元测试；`set/remove` 仅修改 `devenvlite.conf` 或 `/etc/environment` 对应行，保留注释与其他行。
- `macos.rs`：实现 `EnvironmentVars` 为不支持错误，避免编译失败与 panic。
- 公共函数 `platform_capabilities()` 返回平台与能力字段，由新命令 `get_platform_capabilities` 暴露；不新增信息类插件依赖。

## 前端

- `src/lib/tauri.ts` 调用 `get_platform_capabilities` 并缓存；浏览器预览返回 `preview` 能力。
- 整理、备份、恢复、系统导入、一键应用在能力不支持或平台受限时禁用/提示；中文与英文文案同步。
- `template` 中移除对不存在的 `get_settings` 失败兜底；启动时安全初始化主题。

## 验证

- Rust 单元测试覆盖 Windows `sort_value`、Linux 解析/写回/排序、平台能力。
- Windows 本机运行 `cargo clippy --workspace --all-targets -- -D warnings` 与 `cargo test --workspace`。
- Linux/macOS 由 release 工作流的 `mise run check` 与打包任务验证。
