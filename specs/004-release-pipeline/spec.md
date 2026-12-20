# 功能规格 · 跨平台发布流水线与自动更新

**编号** 004-release-pipeline · **日期** 2026-12-20

## 用户场景与验收

### US1 · 标签驱动的跨平台发布（P1）
维护者推送稳定版标签 `vX.Y.Z`（或手动触发测试标签）后，GitHub Actions 在 Windows、Linux、macOS 各自原生构建、校验并发布安装包；任一平台失败时不发布。

- FR-001 发布工作流在标签推送时运行；版本号从标签同步到 `package.json`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml` 与 `src-tauri/Cargo.lock`，无效标签立即失败。
- FR-002 构建副本在 GitHub Runner 上移除国内镜像配置，使用上游源安装工具与依赖；工具版本仍来自 `mise.toml`。
- FR-003 Windows 构建并校验 NSIS 安装程序、MSI 与更新签名，输出 `target/windows/` 资产与 `.sha256` 以及更新清单片段。
- FR-004 Linux 构建 deb 与 AppImage 更新产物，输出 `target/linux/` 资产与 `.sha256` 以及更新清单片段；macOS 构建 dmg、`.app.tar.gz` 更新产物与签名，输出 `target/macos/` 资产与 `.sha256` 以及更新清单片段（两个架构分别构建）。
- FR-005 发布任务仅在标签推送时执行，下载全部平台产物后逐个校验摘要、必需文件与版本一致，生成 `latest.json`，用 `gh release create` 发布，不覆盖已有发布。
- FR-006 发布所需密钥通过仓库 Secrets 提供：`TAURI_SIGNING_PRIVATE_KEY` 与 `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`（如设置密码）；文档说明获取与配置方式。

### US2 · 自动更新与更新检查（P1）
正式版启动时后台检查更新，用户可手动重试；有新版本时展示版本与发布说明，用户确认后下载、校验并安装，失败可继续使用或重试。

- FR-007 Windows 使用 Tauri updater 下载并安装 NSIS 更新后重启应用；macOS 使用 `.app.tar.gz` 更新产物；Linux AppImage 支持就地更新，deb 用户可前往发布页手动安装。
- FR-008 更新检查仅在 Tauri 正式构建中自动执行；开发模式与浏览器预览跳过自动检查；网络失败不影响启动并提示可重试。
- FR-009 下载过程显示进度，安装前后有明确状态反馈；失败时保留应用可用并显示可重试错误。
- FR-010 更新清单 `latest.json` 与仓库 `releases/latest/download/latest.json` 端点匹配，签名公钥与 `tauri.conf.json` 一致。

## 范围与成功标准
本机 Windows 验证类型检查、Rust 测试、前端测试、未签名/签名构建与打包校验，并用临时密钥验证更新签名与清单生成；Linux/macOS 构建、打包与清单校验由 CI 工作流确认。发布工作流 YAML 通过解析校验。

## 不目标
- 不实现代码签名证书与 macOS 公证；发布物为未签名桌面包，更新签名使用 Tauri minisign 密钥。
- 不在本地自动执行安装器或发布到真实 GitHub Release。
- 不回退或删除已有 Release。
