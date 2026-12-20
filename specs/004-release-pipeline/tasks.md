# 任务 · 跨平台发布流水线与自动更新

- [X] T001 编写 `scripts/prepare-release.ps1` 与各平台打包/校验脚本、`assemble-latest-json.mjs`，并接入 mise 任务。
- [X] T002 重写 `.github/workflows/release.yml` 为三平台并行构建、校验与独立发布任务，固定 Action 版本。
- [X] T003 注册 process 插件与权限，完善 `tauri.conf.json` 更新配置与打包目标。
- [X] T004 实现前端更新检查/下载/安装/重启流程与双语文案，跳过开发与浏览器预览。
- [X] T005 使用临时签名密钥在 Windows 本机完成打包校验与清单生成验证，校验 YAML 与脚本语法。
- [X] T006 更新 README 的 mise 命令、发布流程、Secrets 与平台说明，记录未验证项。

## 验证记录

- 发布脚本：`scripts/prepare-release.ps1` 已在隔离临时副本中验证版本同步（`package.json`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`）、`GITHUB_ACTIONS=true` 时移除国内镜像配置，以及 `v1.2`、`v01.2.3`、`1.2.3`、`v1.2.3-rc1` 无效标签拒绝；全部 PowerShell 脚本通过解析器语法检查。
- Windows 打包：使用临时 Tauri 签名密钥在 Windows 执行 `mise run bundle-windows` 与 `mise run verify-package-windows` 通过，生成 `target/windows/DevEnvLite_0.2.0_x64-setup.exe`、`..._x64.msi`、两份 `.sig`、`.sha256` 与 `updater.json`；校验了未签名状态、可执行文件与内嵌 MSI 程序版本 `0.2.0`、MSI ProductName/版本、摘要与更新签名非空。（临时密钥与 `tauri.conf.json` 公钥不匹配仅触发预期告警，验证后未写入仓库。）
- 更新清单：`scripts/assemble-latest-json.mjs` 在临时目录用真实 Windows 片段与合成 Linux/macOS 片段生成包含 4 个平台（windows-x86_64、linux-x86_64、darwin-aarch64、darwin-x86_64）的 `latest.json`；缺少平台时返回非零退出码。
- 工作流：`.github/workflows/release.yml` 通过 PyYAML 解析；checkout、mise-action、upload-artifact、download-artifact 均固定到具体提交 SHA；build 任务运行 `mise run check/test/test-ui` 与打包校验；publish 任务仅在标签推送且仓库匹配时执行，校验 8 个 `.sha256` 与全部必需资产后合并 `latest.json` 并 `gh release create`。
- 自动更新：`tauri.conf.json` 保持 `createUpdaterArtifacts: true` 与 `releases/latest/download/latest.json` 端点；Rust 注册 `tauri-plugin-process`，权限包含 `process:allow-restart`；前端 `UpdateChecker` 支持后台/手动检查、版本说明、下载进度、安装重启、错误重试与前往发布页；开发模式与浏览器预览跳过自动检查。
- 未验证项：Linux/macOS 的打包脚本仅在 PowerShell/sh 语法与代码审查层面验证，需由 GitHub Actions 真实运行确认；未在真实 GitHub Release 上端到端验证自动更新安装；未使用仓库真实 Secrets 触发线上发布；PowerShell 语法检查之外未运行 actionlint（工作流已通过 YAML 解析）。
