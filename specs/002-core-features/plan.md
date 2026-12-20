# 实施计划 · 环境变量管理核心功能完善

[规格](spec.md) · [任务](tasks.md) · [开发指南](../../README.md)

## 后端（Rust / Tauri）

- `src-tauri/src/lib.rs`：改为同步 `run()`，在 `setup` 中用 `tauri::async_runtime::block_on` 完成数据库初始化与迁移并 `manage(AppState)`，消除首次调用竞态；补齐 `tauri-plugin-process` 供前端重启安装更新；托盘增加“显示主窗口”。
- `src-tauri/src/command/*`：去掉 `unwrap`/`expect`；校验 scope、名称、键值、URL 协议、超时与响应大小；文件导出/备份改用 `std::fs` 原子写入并确保目录存在；应用配置失败返回具体键名错误。
- `src-tauri/src/service/*`：按 `sort` 排序分组与变量；删除分组改为事务级联删除映射与变量；新增/更新校验目标存在；保留 `MutationsService` 中被命令使用的方法，删除未用代码。
- `src-tauri/src/model/*`：保留排序值，键值与配置清洗逻辑；导出/导入结构兼容旧格式。
- `src-tauri/src/command-backup.rs` 为旧实现且未注册，删除。

## 前端（Vue 3 / TypeScript）

- 新增 `src/lib/tauri.ts` 统一封装 `isTauri()`、调用回退、确认对话框与平台能力读取，浏览器预览下返回合理默认值。
- 修复 `ImportDialog` 名称校验错误、`EditPopover`/`EditVariableGroup`/`EditEnvironmentVariable` 的懒加载与数字字段、`CollateDialog` 勾选状态、`BackupDialog` 忽略路径字段、`RecoverDialog` 校验等问题。
- 删除操作增加确认；复制/保存等操作增加成功提示；应用配置、恢复备份保留确认与错误提示。
- `App.vue` 增加 Suspense 回退与空配置处理；主题初始化集中到应用启动；删除未使用的 `views/about`、`composables/dialog.ts`、重复的 About。
- 更新中英文文案，保持键一致。

## 验证

- Rust 集成测试使用临时 SQLite 文件覆盖配置/分组/变量事务与级联删除、排序与校验。
- 前端 Vitest 覆盖 `validateUrl`、默认值、平台能力与更新流程纯逻辑。
- Windows 本机运行 `mise run check`、`test`、`test-ui`、`build`，并启动桌面或前端预览验证主要交互。
