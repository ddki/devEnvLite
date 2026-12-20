# 功能规格 · macOS 完整适配

**编号** 005-macos-full-support · **日期** 2026-12-20

## 用户场景与验收

### US1 · macOS 用户环境变量完整能力（P1）
macOS 用户可以读取、设置、删除、整理、备份、恢复并一键应用用户环境变量，不需要管理员权限，新开的终端与后续由 launchd 启动的应用能够获得这些变量。

- FR-001 用户环境变量存储在 `${XDG_CONFIG_HOME:-$HOME/.config}/devenvlite/env`，采用 `export KEY='VALUE'` 行格式，保留注释与无关行。
- FR-002 写入时幂等维护 `~/.zshenv`（或 `$ZDOTDIR/.zshenv`）与 `~/.bash_profile` 中的受管引用块，使新终端加载该文件；变量清空时移除受管引用块。
- FR-003 写入时生成 `${XDG_CONFIG_HOME:-$HOME/.config}/devenvlite/apply-env.sh` 与 `~/Library/LaunchAgents/io.github.ddki.devenvlite.env.plist`，在登录时通过 `launchctl setenv` 同步到 launchd 环境；当前会话通过 `launchctl setenv/unsetenv` 立即生效。
- FR-004 名称必须是合法 POSIX 环境变量名（字母、数字、下划线且不以数字开头），值不能包含换行符或空字符；校验失败返回可理解的中文错误。
- FR-005 整理操作使用 `:` 作为路径分隔符排序并保留大小写不敏感顺序；一次调用批量写入，避免重复写文件与重复进程调用。

### US2 · macOS 系统环境变量完整能力（P1）
macOS 用户可以读取、设置、删除、整理、备份、恢复并一键应用系统环境变量；写入时通过系统管理员授权完成，用户取消或失败时给出明确错误且不留下半安装文件。

- FR-006 系统环境变量存储在 `/etc/devenvlite/env`（0644），通过 `/etc/zshenv` 与 `/etc/profile` 的受管引用块对全部用户的 shell 生效。
- FR-007 写入时安装 `/etc/devenvlite/apply-system-env.sh`（0755）与 `/Library/LaunchAgents/io.github.ddki.devenvlite.system-env.plist`（0644），在用户登录时通过 `launchctl setenv` 把系统变量同步到 GUI 会话；脚本跳过被用户环境变量覆盖的同名键。
- FR-008 系统范围写入与删除通过 `osascript` 的 `do shell script ... with administrator privileges` 一次性提权完成，批量应用/恢复只弹出一次授权；用户取消或授权失败时返回明确错误。
- FR-009 清空全部系统变量时移除受管脚本、LaunchAgent、环境变量文件以及 `/etc/zshenv`、`/etc/profile` 中的受管块。
- FR-010 同名变量在 shell 与 launchd 中均以用户范围覆盖系统范围；删除某范围变量后按剩余的另一范围值重新同步 `launchctl`。

### US3 · macOS 桌面交互与发布产物（P1）
macOS 用户的桌面体验符合系统习惯，安装包具备完整应用签名密封，自动更新失败时给出可操作提示。

- FR-011 `get_platform_capabilities` 在 macOS 返回读写、整理、备份、恢复、应用全部可用；前端入口不再禁用。
- FR-012 点击 Dock 图标且没有可见窗口时重新显示主窗口；macOS 托盘图标左键显示菜单，保留“显示主窗口”和“退出”。
- FR-013 使用 Tauri 默认 macOS 应用菜单（保留标准编辑/窗口菜单）；窗口关闭隐藏到菜单栏，单实例唤起已有窗口。
- FR-014 macOS 构建使用 ad-hoc 签名（`bundle.macOS.signingIdentity = "-"`），打包脚本校验 `.app` 存在 `_CodeSignature` 并通过 `codesign --verify --deep --strict`。
- FR-015 自动更新安装失败时在 macOS 上追加“应用需位于应用程序文件夹”的中英文提示。

### US4 · 文档、测试与发布（P2）
项目文档、规格与发布产物与 macOS 支持保持一致。

- FR-016 更新 README 功能表、macOS 平台说明、安装说明（Gatekeeper 处理方式）、CHANGELOG、项目章程与相关规格。
- FR-017 补充 POSIX 引号解析/导出格式、受管块、launchctl 脚本、LaunchAgent plist 与 AppleScript 转义的跨平台单元测试，并在 Windows 与 Linux/macOS CI 运行完整检查、测试、构建与打包校验。
- FR-018 提交代码并发布新版本（包含 macOS arm64/x86_64 安装包与更新清单），回复仓库中的 macOS 安装包 issue。

## 成功标准
- 本机 Windows 通过 `mise run check`、`mise run test`、`mise run test-ui`、`mise run build`。
- GitHub Actions `Release` 的 Windows、Linux、macOS arm64、macOS x86_64 构建校验全部通过，生成并发布安装包与 `latest.json`。

## 不目标
- 不引入 Apple Developer ID 证书与公证流程（仓库未提供凭据；保留后续接入空间）。
- 不解析用户任意 shell 配置或第三方版本管理器配置，仅维护当前应用管理的环境变量。
- 不做账号、云同步或跨设备同步。
