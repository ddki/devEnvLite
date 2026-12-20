# 任务 · 跨平台支持与环境变量能力边界

- [X] T001 条件编译平台实现，修复 Windows 删除键与错误转换。
- [X] T002 实现 Linux `environment.d` 与 `/etc/environment` 读写、纯函数解析与排序及单元测试。
- [X] T003 实现 macOS 不支持错误与平台能力查询命令 `get_platform_capabilities`。
- [X] T004 前端接入平台能力，禁用/提示不支持的入口并更新双语文案。
- [X] T005 运行 Rust 测试、Clippy 与本机构建，记录未验证平台项。

## 验证记录

- 模块条件编译：`environment_vars/mod.rs` 按 `target_os` 导出 `windows`、`linux`、`macos` 实现，`posix.rs` 公共纯函数在所有平台参与编译与测试。
- Windows：`remove_key` 改为 `delete_value`；系统范围权限错误转换为“修改系统环境变量需要管理员权限”；排序分隔符 `;`。
- Linux：用户范围读写 `$XDG_CONFIG_HOME/environment.d/devenvlite.conf`（默认 `~/.config/environment.d/devenvlite.conf`），合并读取 `*.conf`，删除键时清理该目录下相关条目；系统范围读写 `/etc/environment` 并保留注释/无关行；排序分隔符 `:`。纯函数测试覆盖注释、引号、含等号值、合并覆盖、更新保留注释、追加/删除、格式转义。
- macOS：`macos.rs` 实现所有操作返回明确“不支持修改系统环境变量”错误，不再因缺少实现编译失败或 panic。
- 平台能力：`get_platform_capabilities` 返回 os/arch 与读写、整理、备份、恢复、应用、自动更新能力及说明；前端整理/备份/恢复/应用/系统导入入口按能力禁用并显示提示。
- 本机验证：Windows 上 `mise run check`（含 Clippy `-D warnings`）与 `mise run test`（含平台能力测试）通过。
- 未验证项：Linux 的 `environment.d` 与 `/etc/environment` 实际文件写入及 macOS 编译路径无法在本机 Windows 执行，需由 Linux/macOS CI 构建与后续人工验证确认。
- 后续变更：macOS 不再返回“不支持”，完整环境变量能力见 `specs/005-macos-full-support/`。
