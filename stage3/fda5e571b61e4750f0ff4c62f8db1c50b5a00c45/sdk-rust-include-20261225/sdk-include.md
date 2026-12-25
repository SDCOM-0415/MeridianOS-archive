# 3A：Rust SDK 的 include! 绑定组合

2026-12-25 UTC，Linux x86-64 云端容器。主仓 `fda5e571b61e4750f0ff4c62f8db1c50b5a00c45`，tree `ce217ba96a6becd4c5da3d64dee93f8ca4b034a0`，父 `fb73ab381bdb0a9e2f57c113c5f1330b4afa3926`。固定 Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2；裸目标使用独立校验的官方 `x86_64-unknown-none` core。

从干净源树用 `nice -n19 make --no-print-directory -j1 RUSTC=/unavailable/rustc sdk-dist sdk-lines sdk-sysroot` 生成交付，复制成独立只读 SDK（路径含空格），从包装源码之外运行。原版和新版交付对比：只更新实际分发的 BUILDING.md 和 decimal_v1.rs，C/C++ 头与静态归档逐字节相同。后者 SHA256 `7e16297deae4ca58f5cc69c684825e711d0e8e4e26fa31bd7f24ae98d1cb41fc`。

- 从新版 SDK 文档逐字提取完整 `no_std` 例子，旧版同时以 `include!` 引入参数数据与十进制模块，宿主 Rust 及 `x86_64-unknown-none` 都返回 `error[E0753]: expected outer doc comment`。旧版 `#[path]` 对照两端可用；只将十进制绑定第一行改为普通注释后，两种导入方式在新版两端都可用。
- 有效组合用宿主 `rustc --edition=2021 --test` 连接真实字节库运行，共 3 组 × 3 测试。确认 COUNT=064、0、u64::MAX、缺项、坏块、版本、空数字、错误数字、溢出。虽然坏块和数字语法错误都为 2，示例仍分别显示 Input 与 Number，不合并 ABI 错误域。
- 裸目标用复制 SDK 的 `rustc.rsp` 与独立裸目标 core 生成对象，`ld.lld -m elf_x86_64 -r -static -T component.ld` 链接同一归档，三组有效对象均为入口 0、程序头 0 的 ELF64 ET_REL，`nm -u` 无输出。从未执行裸目标对象。
- GCC C17/G++ C++17，`-Wall -Wextra -Werror`，旧/新两个 SDK × 两语言，各用真实字节库连接并运行七项 COUNT 对照，28/28。独立 Clang 19 在宿主/裸目标、C/C++、旧/新各编译共八次，验证布局和错误常量，同一目标/语言前后生成汇编一致。旧版的有意拒绝与只读审查工具两次 EROFS 均不计作通过；后者未否定在可写隔离区成功生成的真实对象。

## 产品构建

用固定工具归档 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，`LC_ALL=C TZ=UTC nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`；紧凑版附加 `RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1`。默认及紧凑均各通过 23 项检查；各 7 项产品与父版逐字节一致。默认 BIOS Live 1,019,904 B，紧凑 1,031,680 B。无新增 QEMU、磁盘或真机运行验证；不声称已经有进程入口、权限或执行支持。不改变 ABI、归档成员、错误序号或系统镜像。

记录只保留摘要；没有生成物、完整日志、tarball 或截图入仓。
