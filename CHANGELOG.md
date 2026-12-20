# 📄 更新日志

## 0.3.0 (2026-12-20)

### ✨ 新增功能 | A new feature

* macOS 完整支持用户环境变量：读写 `~/.config/devenvlite/env`，自动维护 `~/.zshenv`/`~/.bash_profile` 受管引用块、用户 LaunchAgent 与当前会话 `launchctl` 环境。
* macOS 完整支持系统环境变量：读写 `/etc/devenvlite/env`，维护 `/etc/zshenv`、`/etc/profile` 与系统 LaunchAgent，通过 `osascript` 管理员授权一次性批量安装，用户范围覆盖系统范围。
* macOS 支持一键应用、整理、备份与恢复；平台能力接口不再禁用这些入口。
* macOS 桌面适配：点击 Dock 图标重新显示主窗口，托盘左键显示菜单，单实例通知使用菜单栏表述。
* macOS 安装包启用 ad-hoc 签名，打包脚本校验 `_CodeSignature` 与 `codesign --verify --deep --strict`。
* macOS 自动更新失败时提示确认应用位于「应用程序」文件夹，并补充中英文案。
* 补充中英文更新提示、README 安装说明与 macOS 平台说明。

### 🐛 修复缺陷 | A bug fix

* 应用与恢复环境变量改为按范围批量写入，避免 macOS 系统范围重复弹出管理员授权；恢复失败时返回具体错误而非逐项静默失败。
* 修复 POSIX 环境文件引号解析，支持单引号转义、双引号转义与 `export` 前缀。

## 0.2.0 (2026-12-20)

### ✨ 新增功能 | A new feature

* 引入 Spec Kit 工作流（`.specify/`、`.agents/skills/`、`specs/`、`AGENTS.md`）与 AI Coding 协作章程。
* 使用 mise 统一管理工具链版本、常用命令、环境变量与国内镜像（`.cargo/config.toml`、`mise.toml`），并提供跨平台打包校验脚本。
* GitHub Actions 跨平台构建与发布 Windows NSIS/MSI、Linux deb/AppImage、macOS dmg/`.app.tar.gz`，生成并发布自动更新清单 `latest.json`。
* 自动更新流程升级：启动后台检查、手动检查、版本说明、下载进度、确认安装、失败重试与前往发布页。
* Linux 支持用户环境变量（`environment.d`）与系统环境变量（`/etc/environment`）；macOS 明确提示不支持修改系统环境变量并提供平台能力禁用。
* 新增 Rust 集成测试与前端 Vitest 测试，新增平台能力查询命令。

### 🐛 修复缺陷 | A bug fix

* 修复启动时数据库初始化竞态导致前端首次调用可能失败的问题。
* 修复 Windows 删除环境变量误用删除子键、导入对话框文件名称校验错误、表单序号类型、界面整页刷新、每行预加载等问题。
* 修复应用配置、导出、备份与恢复命令中的 panic/错误处理问题，完善名称与键值校验及事务级联删除。
* 修复自动更新缺少 `tauri-plugin-process` 注册与重启权限的问题。

### ⬆️ 依赖升级 | Dependencies

* 前端升级到 Vue 3.5、Vite 8、Tailwind CSS 4、reka-ui 2、`@lucide/vue`、Biome 2、Vitest 5；TypeScript 使用与 vue-tsc 兼容的最新 6.0 版本。
* 后端升级到 Tauri 2.13、SeaORM 2、reqwest 0.13（rustls）、ulid 3、winreg 0.56，并启用 Rust edition 2024。
* 移除未使用的 radix-vue、release-it/commitizen、husky/lint-staged、mitt 与过时配置。

## [0.1.2](https://github.com/ddki/devEnvLite/compare/v0.1.1...v0.1.2) (2025-09-10)

### ✨ 新增功能 | A new feature

* :sparkles: add about ([9be3e6b](https://github.com/ddki/devEnvLite/commit/9be3e6b1d86b201b16672a380f499cbfbfd66ced)), closes [#3](https://github.com/ddki/devEnvLite/issues/3)

## [0.1.1](https://github.com/ddki/devEnvLite/compare/...v0.1.1) (2025-09-09)

### ✨ 新增功能 | A new feature

* :sparkles: v0.1.0 done ([760f8ed](https://github.com/ddki/devEnvLite/commit/760f8edc19b1b4c43ac11d25581e9a63e6dd4e90))

### 🐛 修复缺陷 | A bug fix

* **ui,docs,build:** :bug: fix issues ([61455a2](https://github.com/ddki/devEnvLite/commit/61455a22ccf44f9abe6fec4b34f5d58cd4fd5ae0)), closes [#1](https://github.com/ddki/devEnvLite/issues/1) [#2](https://github.com/ddki/devEnvLite/issues/2) [#3](https://github.com/ddki/devEnvLite/issues/3) [#4](https://github.com/ddki/devEnvLite/issues/4)

## [0.1.0](https://github.com/ddki/devEnvLite/compare/...v0.1.0) (2025-09-09)

### ✨ 新增功能 | A new feature

* :sparkles: add auto update ([c0b3e83](https://github.com/ddki/devEnvLite/commit/c0b3e83134898b3f7b3bc6a98b063a1424e0d467))
* :sparkles: add sea-orm ([5ed229a](https://github.com/ddki/devEnvLite/commit/5ed229a8deb59bd6ef214cafabe6cbaff8f24135))
* :sparkles: add something ([2fe270c](https://github.com/ddki/devEnvLite/commit/2fe270cf74c85ca60e71c251d6c1908e18ae9142))
* :sparkles: build mode and change base dir ([ce7c2fb](https://github.com/ddki/devEnvLite/commit/ce7c2fbf8256a164daec8f113f9f10727d3c8c1b))
* :sparkles: change app store dirs ([97ba527](https://github.com/ddki/devEnvLite/commit/97ba527ad3fce1c335e21001b3f3472b09644275))
* :sparkles: change db sql ([09acab5](https://github.com/ddki/devEnvLite/commit/09acab575489d3260769ee11429e0401348c2b5a))
* :sparkles: clean config. update readme file. ([c5c9b91](https://github.com/ddki/devEnvLite/commit/c5c9b913477ced481f103d4cd8773c0785367ab9))
* :sparkles: export config ([df2e9db](https://github.com/ddki/devEnvLite/commit/df2e9db01a5cf91176725ca774290d0952ca06d4))
* :sparkles: replace toast ([b7592ea](https://github.com/ddki/devEnvLite/commit/b7592eaacdf261158477f06794a1818cdbf7fd07))
* :sparkles: rewrite font ([c947c79](https://github.com/ddki/devEnvLite/commit/c947c79ef4e8766036411bef8be2a6b137795601))
* :sparkles: rewrite something ([bd94ed0](https://github.com/ddki/devEnvLite/commit/bd94ed02c62383b66b7dd458e7ff037d6b1ddb88))
* :sparkles: setting ([0f025b7](https://github.com/ddki/devEnvLite/commit/0f025b7c58ff98d7284c878e142251abaea1361b))
* :sparkles: setting store ([e032058](https://github.com/ddki/devEnvLite/commit/e0320584c4eaa81d3ad9d77648c5fc7390501f6a))
* :sparkles: support sea-orm ([85f8019](https://github.com/ddki/devEnvLite/commit/85f80190d6336980d7c0cb43969066dc4c8a6bf1))
* :sparkles: support sea-orm ([0fcda9c](https://github.com/ddki/devEnvLite/commit/0fcda9cb2f268ac01cac107aa5d0a725cc71251f))
* :sparkles: support sea-orm ([2d1ef7b](https://github.com/ddki/devEnvLite/commit/2d1ef7be84862c1605e8e3ec18616b322cfa1d67))
* :sparkles: update shadcn-vue ui components ([e082f67](https://github.com/ddki/devEnvLite/commit/e082f676840959d005cbb8b8f9f6fa5c0bed9e05))
* :sparkles: update shadcn-vue,tailwindcss4... ([0363717](https://github.com/ddki/devEnvLite/commit/0363717966f99f30b6f7e542404b7e3efd9dbe94))
* :sparkles: upgrade dependencies version ([0a1a069](https://github.com/ddki/devEnvLite/commit/0a1a06946befadcedf99fc4ddb59a8b2a93cf4d0))
* :sparkles: upgrade dependencies version ([7f6f8cd](https://github.com/ddki/devEnvLite/commit/7f6f8cd0e11a6ca6a29c14bd14ead2197904437f))
* :sparkles: use async component to check for update ([abe0bce](https://github.com/ddki/devEnvLite/commit/abe0bceba21a3bc2d5aeed8ed9c341cf4327298d))
* **config:** :sparkles: apply config ([c50f97f](https://github.com/ddki/devEnvLite/commit/c50f97f9cc458687e5fd718fafc91588ce0df822))
* **config:** :sparkles: import config form file done. ([0a9955f](https://github.com/ddki/devEnvLite/commit/0a9955f54172d571394f3532a74d16cb56a07b84))
* **header:** :sparkles: rewrite collate ([934f064](https://github.com/ddki/devEnvLite/commit/934f064bc4eaaeaa613bab0024c9f0a08433ffbb))
* **os:** :sparkles: os environment variable to bakcup and recover. ([e82c4e3](https://github.com/ddki/devEnvLite/commit/e82c4e336fc6bf6f3d37da968736f43e6509fb1f))

### 📝 文档更新 | Documentation only changes

* :memo: update readme ([409f168](https://github.com/ddki/devEnvLite/commit/409f1683115cae72290572bfb55dc2b9cbe8b9ce))

### ♻️ 代码重构 | A code change that neither fixes a bug nor adds a feature

* :recycle: app setup ([18a1136](https://github.com/ddki/devEnvLite/commit/18a11366d057cca5d29074691f7dde3df038af49))
* :recycle: env_config ui and replace some icon ([2d91c18](https://github.com/ddki/devEnvLite/commit/2d91c1849b415d64b5f05aa75e554ac3cb9b70f4))
* :recycle: fix cannot scroll panel ([03289f9](https://github.com/ddki/devEnvLite/commit/03289f99878cb0d0c9565402d7f3b5c98d2e9f48))
* :recycle: rewrite components ([f9f4065](https://github.com/ddki/devEnvLite/commit/f9f40651716bcaf459c7f502df291afa845045fc))
* :recycle: rewrite env config ([eb5410b](https://github.com/ddki/devEnvLite/commit/eb5410ba08b658df16fb45e0ee0b6b42c0acf5e0))
* :recycle: rewrite environment variable components ([700b183](https://github.com/ddki/devEnvLite/commit/700b18307057594da79ecc7b6a85edb208038053))
* :recycle: rewrite font ([2025457](https://github.com/ddki/devEnvLite/commit/20254574bbefb25cecf59fdadf91b6a6ef03d456))
* :recycle: rewrite setting ([7a5f6a3](https://github.com/ddki/devEnvLite/commit/7a5f6a32afc7d0019bbb4197b5e84c522ac15bbb))
* :recycle: rewrite settings ([a6bd3a1](https://github.com/ddki/devEnvLite/commit/a6bd3a13539079522c8b6b6bd71898d360845f7e))
* :recycle: rewrite something ([115a9e5](https://github.com/ddki/devEnvLite/commit/115a9e58139e0764ee2d6bf2d338a8348517bb1f))
* :recycle: rewrite something ([d37644a](https://github.com/ddki/devEnvLite/commit/d37644a61a4e1e24a0b283b5e358c09c92bbd726))
* :recycle: rewrite something ([ae3fb52](https://github.com/ddki/devEnvLite/commit/ae3fb5266a983ec6f3645182a47ba40a77bc3c66))
* :recycle: rewrite something ([512f8da](https://github.com/ddki/devEnvLite/commit/512f8daf73dd68375023349252545ead66ca76cd))
* :recycle: rewrite something ([3b28e7a](https://github.com/ddki/devEnvLite/commit/3b28e7ab29c599986394585cb8525716c32ee894))
* :recycle: use sqlite ([950b9d6](https://github.com/ddki/devEnvLite/commit/950b9d6a17c2eafe9554948597cd4c2aa9983f34))
* **os:** :recycle: change environment variable ui and rewrite collate function ([f1b3d30](https://github.com/ddki/devEnvLite/commit/f1b3d307735ff610c845929e3aa3bfb8c8ab82d5))

###  📦️ 构建相关 | Changes that affect the build system or external dependencies

* :package: update dependencies version and volta toolchain version ([4f4dc9a](https://github.com/ddki/devEnvLite/commit/4f4dc9a1f132d665ee6eb0d16a0ffdc7a2abe1e2))
* :package: update tauri updater pubkey and fix release workflow ([4e38e43](https://github.com/ddki/devEnvLite/commit/4e38e43bb7b7287974c3d4de56b87d14dd4d4b6d))
* **github action:** :package: fix github action workflow ([0101c72](https://github.com/ddki/devEnvLite/commit/0101c7289f7a0aec8adef88357b8f8b9a6d6775b))
* **github action:** :package: fix release workflow ([0971a9a](https://github.com/ddki/devEnvLite/commit/0971a9a063b94e51203a71d10cd78e5c4f3b2c8e))
* **github action:** :package: fix release workflow ([32e78a5](https://github.com/ddki/devEnvLite/commit/32e78a5e3fdadfe4d6e42007b098ad9feec4844e))
* **github action:** :package: fix release workflow ([ba09c11](https://github.com/ddki/devEnvLite/commit/ba09c11f6c59874062bae4722f396d6e13539420))
* **github action:** :package: fix release workflow ([73c03d7](https://github.com/ddki/devEnvLite/commit/73c03d76f7367f3615b112fef0714b52aa77df3e))
* **github action:** :package: fix release workflow ([4e1a9a9](https://github.com/ddki/devEnvLite/commit/4e1a9a950ac8c2ff2290a66e669333943b25bb5f))
* **github action:** :package: fix release workflow ([9d7a533](https://github.com/ddki/devEnvLite/commit/9d7a5337e5e12b0f5a221b27952892dffc8a8758))
* **github action:** :package: fix release workflow ([a6bdc90](https://github.com/ddki/devEnvLite/commit/a6bdc906fcf5d4f12e6c6916c84fb75e2c6dfe9e))

### 🎡 持续集成 | Changes to our CI configuration files and scripts

* :ferris_wheel: update github action script ([f805e8a](https://github.com/ddki/devEnvLite/commit/f805e8a2266e24773d483c40fdb6505184cf6b8a))
* :ferris_wheel: update release-it and cz-git config ([89e338b](https://github.com/ddki/devEnvLite/commit/89e338b6fc437d7db2ea9ab317ea3f68dbc1ed13))

### 🔨 其他修改 | Other changes that do not modify src or test files

* :hammer: update dependencies version ([9aed98d](https://github.com/ddki/devEnvLite/commit/9aed98d7aa42c583c8c594ef2ebe681e88622544))
* :hammer: upgrade dependencies version ([6cadb83](https://github.com/ddki/devEnvLite/commit/6cadb830d51460171b587c6540039aa759d5c1b9))
* :hammer: upgrade dependencies version ([73e1eda](https://github.com/ddki/devEnvLite/commit/73e1edad0636abca616557a5dcca97973069d6db))
