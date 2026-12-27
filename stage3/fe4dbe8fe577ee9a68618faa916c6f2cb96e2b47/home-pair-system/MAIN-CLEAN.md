# 实际 main 增量合并后的干净默认构建

- 2026-12-27，北京时间；主仓 fe4dbe8fe577ee9a68618faa916c6f2cb96e2b47、树 34dcb5917e8d74418ea99d5b907199a070c72afc，从 main 的确切提交创建全新空构建目录。两批可选功能（普通前台 IPC 与双盘系统只读核验）同时在此树上，默认未启用。
- x86-64 Linux 容器，固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，Rust 1.85.1 与 Clang/LLVM 19。命令 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check`（仓库配套 Rust 目标入口）。默认 UEFI、BIOS 建置及主机测试通过；关键段 `Ran 23 tests` / `OK`。
- 全量记录仅留 SHA256：`45cd835a5a7a77be3e99ef98d1eb08b93608345e2ec59fcb6b50c6f72723c8fe`。本组未启 QEMU、无截图，不证明可选功能的来宾运行、双盘盘写、登录或阶段验收。
