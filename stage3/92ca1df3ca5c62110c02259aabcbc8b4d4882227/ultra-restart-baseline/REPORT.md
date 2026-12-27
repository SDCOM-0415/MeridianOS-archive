# 6.3 Astra Ultra 续作：主仓干净基线构建

- 日期：2026-12-27 UTC+08；主仓 `92ca1df3ca5c62110c02259aabcbc8b4d4882227`，树 `c07d5d92cef828c3ee79a4c73af7cf4b20afb4a3`；全新 `git clone --depth 1 --no-tags --single-branch --branch main`。没有改代码、刊发 tag 或 Release。
- Linux x86-64 云端隔离容器；固定日期和工具索引 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。恢复此前丢失的临时盘工具：由 Debian trixie 签名包索引下载到临时目录，不改宿主软件；`mke2fs`、`e2fsck` 1.47.2，`sfdisk` 2.41.5。本组只构建和执行宿主测试，没有 QEMU 和来宾截图。
- 从干净构建目录执行 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check`（仓库配套的 Rust 1.85.1 目标编译入口）。完成默认 PE、BIOS 映像及宿主检查。关键单测末尾：`Ran 23 tests`、`OK`。全量构建日志 SHA256 `febc2c2dd3979c51e078fdf7ac29758429c8409379e3e809f8b342e19f91f9ff`。
- 没有重跑已知失败的来宾镜像。挂载读取在首待处理检查到期依旧是待修复状态；进程 IPC、真实普通登录及 HOME 写入未在来宾验收，路线图未改。
