# 实施计划 · 跨平台发布流水线与自动更新

[规格](spec.md) · [任务](tasks.md) · [开发指南](../../README.md)

## 脚本与 mise 任务

- `scripts/prepare-release.ps1`：校验 `vMAJOR.MINOR.PATCH` 标签；同步版本到四个文件；在 `GITHUB_ACTIONS=true` 时保留 `[tools]` 及之后内容以移除国内镜像配置。
- `scripts/package-windows.ps1`：调用 `pnpm exec tauri build --ci --bundles nsis,msi`（使用 `TAURI_SIGNING_PRIVATE_KEY` 生成 `.sig`），复制为 `target/windows/` 规范命名资产，校验 MSI ProductVersion、NSIS/MSI 存在、签名文件非空与 SHA-256，写 `.sha256` 与 `updater.json` 片段。
- `scripts/package-linux.sh`：在 Linux 调用 `tauri build --ci --bundles deb,appimage`，校验 deb 元数据、AppImage 可执行与签名，写 `.sha256` 与 `updater.json` 片段（`linux-x86_64` 指向 AppImage）。
- `scripts/package-macos.sh`：在 macOS 构建 dmg 与 app 更新包，校验 Info.plist 版本与架构、dmg 可验证、`.app.tar.gz.sig` 存在，写 `.sha256` 与 `updater.json` 片段（按架构写 `darwin-aarch64` 或 `darwin-x86_64`）。支持 `--target` 参数。
- `scripts/assemble-latest-json.mjs`：发布任务读取各平台 `updater.json` 合并为 `latest.json`，校验版本与平台键完整。
- `mise.toml` 增加 `bundle-windows`、`verify-package-windows`、`bundle-linux`、`verify-package-linux`、`bundle-macos`、`verify-package-macos`、`release-prepare` 等任务。

## GitHub Actions

- `.github/workflows/release.yml` 使用固定提交 SHA 的 checkout、mise-action、upload-artifact、download-artifact；三平台并行构建并各自上传命名产物。
- Windows Runner 运行 `mise run check/test/test-ui/bundle-windows/verify-package-windows`；Linux Runner 安装 Tauri 构建依赖后运行检查、测试与打包；macOS Runner 使用两个架构矩阵运行检查、测试与打包。
- 发布 job 仅在 `push` 标签时运行，具备 `contents: write` 权限；下载合并产物后校验摘要与资产，生成 `latest.json`，调用 `gh release create` 发布，失败则整体失败。

## 自动更新界面

- 前端 `UpdateChecker.vue` 使用 `@tauri-apps/plugin-updater` 与 `@tauri-apps/plugin-process`：启动后异步检查、可手动检查、有更新弹出确认对话框展示版本/说明，确认后显示进度并安装，完成后调用重启；错误显示重试。
- 浏览器预览与开发模式（`import.meta.env.DEV`）跳过自动检查；Rust 侧注册 `tauri-plugin-process` 并授予 `process:allow-restart` 权限。
- 采用 Tauri 官方更新签名机制，`tauri.conf.json` 的 `createUpdaterArtifacts` 保持开启，端点保持 GitHub Release `latest.json`。

## 验证

- Windows 本机使用临时 `.key` 执行 `mise run bundle-windows` 与 `verify-package-windows`，确认生成 NSIS/MSI、`.sig`、`.sha256`、`updater.json`，并用 `assemble-latest-json.mjs` 验证清单（临时密钥不入库）。
- PowerShell 脚本语法与 YAML 解析校验；Linux/macOS 打包由 CI 结果确认，列入未验证项。
