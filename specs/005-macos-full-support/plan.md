# 实施计划 · macOS 完整适配

**编号** 005-macos-full-support | **日期** 2026-12-20 | **规格**: [spec.md](./spec.md)

## 技术方案

1. **POSIX 解析与导出格式**（`src-tauri/src/environment_vars/posix.rs`）
   - 扩展 `unquote` 支持单引号、双引号、反斜杠转义与 `'\''` 拼接；`parse_env_file` 支持 `export ` 前缀；更新匹配兼容 `export KEY=`。
   - 新增 `format_export_env_value`、`update_export_env_file`，Linux 行为与测试保持不变。
2. **纯逻辑辅助**（`src-tauri/src/environment_vars/macos_helpers.rs`，全平台编译并测试）
   - 受管块插入/替换/移除、shell 单引号转义、用户/系统 launchctl 脚本、LaunchAgent plist、AppleScript 提权命令、键名校验与值校验。
3. **macOS 实现**（`src-tauri/src/environment_vars/macos.rs`）
   - 用户范围：`~/.config/devenvlite/env` + `~/.zshenv`/`~/.bash_profile` 引用 + 用户 LaunchAgent + 当前会话 `launchctl`。
   - 系统范围：`/etc/devenvlite/env` + `/etc/zshenv`、`/etc/profile` 引用 + 系统 LaunchAgent + `osascript` 一次提权安装；同名键用户覆盖系统。
   - 写入采用临时文件 + 原子重命名（保留符号链接与已有权限），批量操作一次落盘。
4. **Trait 与命令**
   - `EnvironmentVars` 增加默认 `set_many`；macOS 覆盖批量实现。
   - `apply_env_config` 与 `recover_os_environment_variables` 改为按范围汇总后一次性批量设置。
   - `platform_capabilities` 将 macOS 标记为全部能力可用并更新说明；同步单元测试。
5. **桌面生命周期**
   - `lib.rs` 使用 `Builder::build` + `App::run` 处理 macOS `RunEvent::Reopen`。
   - 托盘在 macOS 左键显示菜单，其他平台保持左键显示窗口。
   - `tauri.conf.json` 增加 `bundle.macOS.signingIdentity: "-"`。
6. **前端与发布**
   - `UpdateChecker.vue` 在 macOS 更新失败时追加应用程序文件夹提示；补充中英文案。
   - `scripts/package-macos.sh` 增加 `codesign` 存在性、`_CodeSignature` 与 `--verify --deep --strict` 校验。
   - 版本升至 `0.3.0`，更新 README、CHANGELOG、章程与规格，按标签流程发布并回复 issue。

## 验证策略

- Windows 本机：`mise run check`、`mise run test`、`mise run test-ui`、`mise run build`。
- CI：Windows、Linux、macOS arm64、macOS x86_64 原生检查、测试、打包校验；publish 仅在标签推送时执行。
- 未能在本机验证的 macOS 运行行为（launchctl、shell 配置、管理员授权弹窗、Dock 重开）以 CI 构建校验与代码审查为准，并在文档中如实说明。
