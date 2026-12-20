# 功能规格 · 跨平台支持与环境变量能力边界

**编号** 003-cross-platform-support · **日期** 2026-12-20

## 用户场景与验收

### US1 · Windows 完整能力（P1）
Windows 用户可以读取、设置、删除、整理、备份与恢复用户和系统环境变量。

- FR-001 Windows 实现通过注册表读写 `HKCU\Environment` 与 `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment`。
- FR-002 删除键使用删除值操作而不是删除子键；整理分隔符为 `;`；系统范围需要管理员权限时返回明确错误。
- FR-003 读取结果按键名不区分大小写排序返回；设置值为字符串类型。

### US2 · Linux 能力（P1）
Linux 用户可以管理用户与系统环境变量，应用、整理、备份与恢复功能可用。

- FR-004 用户范围读写 `$XDG_CONFIG_HOME/environment.d`（默认 `~/.config/environment.d`）下的 `*.conf`，工具写入/删除自身管理的 `devenvlite.conf`，读取按文件名顺序合并。
- FR-005 系统范围读写 `/etc/environment`，无权限时返回可理解的权限错误；整理分隔符为 `:`。
- FR-006 解析与格式化逻辑为纯函数并有单元测试，支持注释、空行、等号值与引号值，保留无关行。

### US3 · macOS 与平台能力声明（P1）
> 注：macOS 环境变量完整支持已由 [005-macos-full-support](../005-macos-full-support/spec.md) 实现，本节的“不支持”约束已被取代。

macOS 用户可以管理配置、分组与环境变量记录，但不能修改系统环境变量；界面明确说明限制而不是崩溃或误报。

- FR-007 `environment_vars` 模块按目标平台条件编译；macOS 实现返回“不支持修改系统环境变量”的明确错误。
- FR-008 提供 `get_platform_capabilities` 命令，返回平台名称、是否支持环境变量读写/整理/备份/恢复/应用与自动更新安装。
- FR-009 前端根据能力禁用或提示相关入口（整理、备份、恢复、系统导入、一键应用），保留配置管理能力。
- FR-010 Windows、Linux、macOS 三平台均可通过 `cargo check`（各平台原生环境）与 Tauri 构建；不支持的平台代码不包含 `todo!()`。

## 范围与成功标准
本机 Windows 运行 Rust 测试覆盖 Windows 与纯逻辑；Linux 构建与行为由 CI 及单元测试确认；macOS 构建与能力提示由 CI 确认。

## 不目标
- 不在 macOS 上修改 shell 配置文件或系统环境变量。
- 不引入提权辅助程序；Linux 系统环境变量写入无权限时仅报错。
