<div align="center" id="top">
  <img src="./.github/logo.ico" alt="devEnvLite" />

  &#xa0;
</div>

<h1 align="center">DevEnvLite</h1>

<p align="center">
  <a href="https://github.com/ddki/devEnvLite/releases">
    <img alt="Github release" src="https://img.shields.io/github/release/ddki/devEnvLite">
  </a>

  <a href="https://github.com/ddki/devEnvLite/blob/main/LICENSE">
    <img alt="License" src="https://img.shields.io/github/license/ddki/devEnvLite">
  </a>

  <a href="https://github.com/ddki/devEnvLite/issues">
    <img alt="Github issues" src="https://img.shields.io/github/issues/ddki/devEnvLite" />
  </a>

  <a href="https://github.com/ddki/devEnvLite/forks">
    <img alt="Github forks" src="https://img.shields.io/github/forks/ddki/devEnvLite" />
  </a>

  <a href="https://github.com/ddki/devEnvLite/stargazers">
    <img alt="Github stars" src="https://img.shields.io/github/stars/ddki/devEnvLite" />
  </a>
</p>

<h4 align="center">
  一个环境变量管理和配置工具。 A lightweight tool for managing and configuring environment variables.
</h4>

<hr>

<p align="center">
  <a href="#dart-about">About</a> &#xa0; | &#xa0;
  <a href="#sparkles-features">Features</a> &#xa0; | &#xa0;
  <a href="#rocket-technologies">Technologies</a> &#xa0; | &#xa0;
  <a href="#gear-development">Development</a> &#xa0; | &#xa0;
  <a href="#robot-ai-coding--spec-kit">AI Coding</a> &#xa0; | &#xa0;
  <a href="#package-release">Release</a> &#xa0; | &#xa0;
  <a href="#arrow_down-installation">Installation</a> &#xa0; | &#xa0;
  <a href="#memo-license">License</a>
</p>

## :dart: About ##

DevEnvLite 是一个基于 Tauri 2 的跨平台桌面工具，用于管理环境变量配置、分组与环境变量，并支持将配置一键应用到系统环境变量、整理环境变量值、备份与恢复。

项目此后完全使用 AI Coding 方式开发，使用仓库内的 Spec Kit 工作流与 mise 工具链管理，详见 [AGENTS.md](AGENTS.md) 与 [.specify/memory/constitution.md](.specify/memory/constitution.md)。

## :sparkles: Features ##

| 功能 | 功能描述 | Windows | Linux | macOS |
| --- | --- | --- | --- | --- |
| 多语言 | 支持中英文切换 | ✅ | ✅ | ✅ |
| 主题切换 | 自动、浅色、深色主题 | ✅ | ✅ | ✅ |
| 自动更新 | 启动后台检查、确认后下载安装并重启 | ✅ | ✅（AppImage） | ✅ |
| 配置管理 | 配置增删改查、激活、导出 | ✅ | ✅ | ✅ |
| 分组管理 | 分组增删改查 | ✅ | ✅ | ✅ |
| 环境变量管理 | 环境变量键值增删改查、复制 | ✅ | ✅ | ✅ |
| 导入配置 | 从系统环境变量、本地文件、网络链接导入 | ✅ | ✅ | ✅ |
| 一键应用 | 将所有激活配置应用到系统环境变量 | ✅ | ✅ | ✅ |
| 一键整理 | 对路径类环境变量值升序排序 | ✅ | ✅ | ✅ |
| 备份与恢复 | 备份/恢复用户与系统环境变量 | ✅ | ✅ | ✅ |
| 托盘与单实例 | 关闭窗口最小化到托盘，单实例唤起已有窗口 | ✅ | ✅ | ✅ |

平台说明：

- **Windows**：用户/系统环境变量来自注册表；修改系统环境变量需要管理员权限。
- **Linux**：用户环境变量写入 `$XDG_CONFIG_HOME/environment.d/devenvlite.conf`（默认 `~/.config/environment.d/devenvlite.conf`），并合并读取该目录下其他 `*.conf`；系统环境变量读写 `/etc/environment`（无权限时返回明确错误）。自动更新仅支持 AppImage 就地更新，deb 用户请从发布页手动升级。
- **macOS**：用户环境变量写入 `~/.config/devenvlite/env`，自动维护 `~/.zshenv`（或 `$ZDOTDIR/.zshenv`）与 `~/.bash_profile` 的受管引用块，并通过 `~/Library/LaunchAgents` 的 LaunchAgent 在登录时同步到 launchd；系统环境变量写入 `/etc/devenvlite/env`，维护 `/etc/zshenv`、`/etc/profile` 与 `/Library/LaunchAgents`，写入或删除时通过系统管理员授权弹窗确认。新开的终端与重新登录或重启后启动的应用可读取变更；同名变量以用户范围覆盖系统范围。自动更新使用 `.app.tar.gz`，请将应用放在「应用程序」文件夹。

![](./images/app-home.png)
![](./images/app-header-1.png)
![](./images/app-header-2.png)
![](./images/app-header-3.png)
![](./images/app-header-4.png)
![](./images/config-apply.png)
![](./images/config-import.png)
![](./images/config-more.png)
![](./images/config-new.png)
![](./images/env-copy.png)
![](./images/env-edit.png)

## :rocket: Technologies

所有技术栈依赖保持 latest 稳定版，并在升级后通过检查与构建验证。

**前端：**

- [Vue](https://vuejs.org/) 3.5
- [TypeScript](https://www.typescriptlang.org/) 6.0（当前与 vue-tsc 兼容的最新稳定版；TypeScript 7 与 `@volar/typescript` 存在 peer 冲突，待上游兼容后升级）
- [Vite](https://vite.dev/) 8
- [Tailwind CSS](https://tailwindcss.com/) 4
- [shadcn-vue](https://www.shadcn-vue.com) / [reka-ui](https://reka-ui.com/)
- [lucide](https://lucide.dev/)（`@lucide/vue`）
- [vue-i18n](https://vue-i18n.intlify.dev/)
- [Biome](https://biomejs.dev/) 2
- [Vitest](https://vitest.dev/) 5

**桌面与后端：**

- [Tauri](https://tauri.app/) 2.13
- [Rust](https://www.rust-lang.org/) 1.100（edition 2024）
- [SeaORM](https://www.seaql.org/) 2 + SQLite
- [Tokio](https://tokio.rs/)、[reqwest](https://docs.rs/reqwest)（rustls）、[winreg](https://github.com/gentoo90/winreg-rs)

**开发工具链（mise 管理）：**

- Node.js 26.15.1、pnpm 12.30.1、Python 3.15.3、Rust 1.100.1
- 国内镜像：mise 下载源替换、`npmmirror`、`rsproxy.cn`（`.cargo/config.toml`）、清华 PyPI

## :gear: Development

### 环境准备

安装 [mise](https://mise.jdx.dev/) 后，在仓库根目录执行：

```bash
mise install        # 按 mise.toml 安装 Node.js、pnpm、Python、Rust
mise run setup      # pnpm install --frozen-lockfile
```

常用任务（均可通过 `mise run <task>` 执行）：

| 任务 | 说明 |
| --- | --- |
| `mise run dev` | 启动 Tauri 桌面开发窗口（前端端口 5173） |
| `mise run web` | 浏览器预览前端（系统环境变量操作禁用） |
| `mise run check` | 前端类型检查、Biome 检查、Rust 格式检查与 Clippy |
| `mise run fmt` | 格式化 Rust 与前端代码 |
| `mise run test` | 运行 Rust 工作区测试 |
| `mise run test-ui` | 运行前端 Vitest 测试 |
| `mise run build` | 构建发布可执行文件（不打包） |
| `mise run bundle-windows` / `verify-package-windows` | 构建/校验 Windows NSIS、MSI 与更新签名 |
| `mise run bundle-linux` / `verify-package-linux` | 构建/校验 Linux deb、AppImage 与更新签名 |
| `mise run bundle-macos` / `verify-package-macos` | 构建/校验 macOS dmg、`.app.tar.gz` 与更新签名 |
| `mise run clean` | 清理 Rust 构建产物 |

Linux 本机需安装 Tauri 构建依赖（与 CI 一致）：

```bash
sudo apt-get install -y libwebkit2gtk-4.1-dev libayatana-appindicator3-dev \
  librsvg2-dev libgtk-3-dev libssl-dev libxdo-dev build-essential patchelf
```

环境变量与镜像集中配置在 `mise.toml` 的 `[settings]`、`[env]` 与 `.cargo/config.toml`；GitHub Actions 构建副本由 `scripts/prepare-release.ps1` 自动切换到上游源。

### 项目结构

```text
.
├── .specify/                  # Spec Kit 脚本、模板、章程与工作流
├── .agents/skills/            # speckit-* 与 ponytail 技能
├── specs/                     # 功能规格、实施计划与任务记录
├── src/                       # Vue 3 前端
│   ├── components/            # 业务组件与 shadcn-vue 组件源码（components/ui）
│   ├── composables/           # 组合式函数
│   ├── lib/                   # Tauri 封装、设置、主题、更新辅助逻辑
│   ├── locales/               # 中英文案
│   └── views/                 # 配置列表、环境变量面板
├── src-tauri/
│   ├── src/command/           # Tauri 命令（参数校验与错误转换）
│   ├── src/service/           # 查询、写入与事务服务
│   ├── src/model/             # 业务模型
│   ├── src/environment_vars/  # 平台环境变量实现（windows/linux/macos/posix）
│   └── migration/             # SeaORM 数据库迁移
├── scripts/                   # 版本同步、跨平台打包校验与更新清单脚本
├── tests/                     # 前端 Vitest 测试
├── mise.toml                  # 工具链、环境变量、镜像与任务
└── .github/workflows/release.yml
```

## :robot: AI Coding & Spec Kit

- 协作指南见 [AGENTS.md](AGENTS.md)，项目原则见 [.specify/memory/constitution.md](.specify/memory/constitution.md)。
- 新功能或缺陷修复先在 `specs/<编号>-<主题>/` 中按 `spec.md` → `plan.md` → `tasks.md` 记录，再实现并按实际验证结果勾选任务。
- 提供的技能位于 `.agents/skills/`：`speckit-specify`、`speckit-plan`、`speckit-tasks`、`speckit-implement`、`speckit-analyze`、`speckit-clarify`、`speckit-checklist`、`speckit-converge`、`speckit-constitution` 与 `ponytail`。
- Spec Kit 脚本可直接运行，例如：

```bash
mise exec -- python .specify/scripts/python/check_prerequisites.py --json
mise exec -- python .specify/scripts/python/create_new_feature.py "描述新功能" --short-name "new-feature"
```

## :package: Release

发布采用标签驱动：推送稳定版标签 `vX.Y.Z` 后，GitHub Actions 在 Windows、Linux、macOS 三个平台原生构建并校验安装包，任一平台失败则不发布。

```bash
git tag v0.2.0
git push origin v0.2.0
```

也可以在 Actions 页面手动触发 `Release` 工作流并填写 `tag` 进行不发布的构建测试。

### 发布资产

- **Windows x64**：`DevEnvLite_<version>_x64-setup.exe`（NSIS，自动更新使用）、`DevEnvLite_<version>_x64.msi` 及各自的 `.sig`、`.sha256`
- **Linux x64**：`DevEnvLite_<version>_amd64.deb`、`DevEnvLite_<version>_amd64.AppImage` 及 `.AppImage.sig`、`.sha256`
- **macOS**：`DevEnvLite_<version>_arm64.dmg` / `DevEnvLite_<version>_x86_64.dmg`、`.app.tar.gz` 及各自的 `.sig`、`.sha256`
- **更新清单**：`latest.json`（由各平台 `updater.json` 片段合并生成）

Windows/Linux 安装包未签名；macOS 使用 ad-hoc 签名（保证 Apple Silicon 可运行与 bundle 完整性），未进行 Apple Developer ID 签名与公证；自动更新依赖 minisign 签名校验。

### 发布所需 Secrets

在仓库 `Settings → Secrets and variables → Actions` 配置：

| Secret | 说明 |
| --- | --- |
| `TAURI_SIGNING_PRIVATE_KEY` | Tauri 更新签名私钥内容或文件路径，需与 `src-tauri/tauri.conf.json` 中的 `plugins.updater.pubkey` 配对 |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | 私钥密码（生成时设置；无密码可留空） |

生成新的更新密钥（请勿提交到仓库）：

```bash
mise exec -- pnpm exec tauri signer generate -w ~/.tauri/devenvlite.key
```

生成后把公钥写入 `src-tauri/tauri.conf.json` 的 `plugins.updater.pubkey`，并把私钥与密码保存到上述 Secrets。发布前可用临时密钥在本地验证打包：

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = "$HOME\.tauri\devenvlite.key"
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = "your-password"
mise run bundle-windows
mise run verify-package-windows
```

### 自动更新

- 更新端点为 `https://github.com/ddki/devEnvLite/releases/latest/download/latest.json`。
- 正式版启动时后台检查更新（开发模式与浏览器预览跳过）；标题栏提供手动检查入口。
- 发现新版本后显示版本号与更新说明，用户确认后显示下载进度并安装，完成后自动重启；失败时应用可继续使用并可重试或前往发布页。
- Windows 使用 NSIS 安装程序更新，macOS 使用 `.app.tar.gz`，Linux 使用 AppImage 就地更新；deb 用户请从发布页手动安装新版本。

## :arrow_down: Installation ##

从 [GitHub Releases](https://github.com/ddki/devEnvLite/releases) 下载对应平台安装包。

项目基于 Tauri 开发。Windows 运行依赖 Microsoft Edge WebView2 Runtime；Windows 10 2004 版本以后系统内置，之前版本需要手动安装：<https://developer.microsoft.com/zh-cn/microsoft-edge/webview2/#download-section>。

*注意：修改 Windows 系统环境变量需要管理员权限运行。*

macOS：Apple Silicon 下载 `arm64` 安装包，Intel 下载 `x86_64` 安装包，打开 dmg 后将 DevEnvLite 拖入「应用程序」。当前未进行 Apple 公证，首次打开若提示无法验证开发者，请在「应用程序」中右键 DevEnvLite 选择「打开」，或执行：

```bash
xattr -dr com.apple.quarantine /Applications/DevEnvLite.app
```

自动更新前请确认应用位于「应用程序」文件夹；修改系统环境变量时按系统提示输入管理员密码即可。macOS 终端或已运行的应用需要重新打开（或重新登录）后才能读取新写入的环境变量。

## :memo: License ##

This project is under license from GPL-3.0. For more details, see the [LICENSE](LICENSE) file.

Made with :heart: by <a href="https://github.com/ddki" target="_blank">ddki</a>

&#xa0;

<a href="#top">Back to top</a>
