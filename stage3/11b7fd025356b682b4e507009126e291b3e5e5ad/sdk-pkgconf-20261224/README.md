# 3A · 静态组件 SDK 的宿主版本查询

2026-12-24 UTC，Linux x86-64 本地容器。验证源 5f462849b1a8f3b4cc4a8fcfe6765e6f89b9ce44，tree e806a5430a6073f75edf291155d9bd5d3df23fa2，父 2bb0852107e55abe9c17c63bcbcf8421c2892f78。仅在已有组件 sysroot 增加三份纯文本描述和对应的复制、说明；不改库、系统 ABI 或运行时。

**结论：** pkgconf 1.8.1 可选。限定到交付目录后，能查到三个静态库的 v1 ABI 和文本扩展 1、拒绝不兼容版本，并实际生成可用的编译和链接参数。只查询静态元数据，不读取运行系统、核验二进制身份或提供用户进程。

## 复验范围

- GNU Make 4.4.1、Clang/Clang++ 和 LLD 19.1.7、ar/nm 2.44、Rust 1.85.1 的外部 x86_64-unknown-none core、GCC 14.2.0 的宿主驱动。低优先级串行测试。无系统编译、QEMU、远程 CI 或发布。
- 各在两份干净检出运行 `make -j1 BUILD=<空构建目录> SDK_AR=ar RUSTC=/unavailable/rustc sdk-sysroot`。制作与原手工链接路径在 PATH 前放置记录调用并失败的 pkgconf、pkg-config 替身，两者均无调用。原 24 文件中 23 个逐字节不变（含三个静态归档、全部头、Rust 声明和示例），仅更新 SYSROOT.md 并增加 3 个 .pc。当前 27 文件与预跑摘要完全一致。
- 将 SDK 复制到普通绝对路径和带空格、中文的路径，设为只读。在各自独立的空工作目录执行随包 `usr/share/meridian/SYSROOT.md` 的可选版本查询，分别不设置和设置 PKG_CONFIG_SYSROOT_DIR。以 `PKG_CONFIG_PATH="$SYSROOT/usr/lib/pkgconfig"` 及 `pkgconf --env-only` 限定来源，检查 --validate / --path、--modversion、--variable=text_abi。三库要求 = 1 均通过，分别要求 >= 2 均返回 1。额外放置受控的 v2 后备目录，普通检索可命中而 --env-only 配合空选定目录不能命中。
- 在上例 Clang/Clang++ 和 ld.lld 命令保留 --sysroot，改用 --static --cflags 与 --static --libs 生成的响应文件；不使用 shell eval。四个查得的版本值与 C 头宏逐一做静态断言。两种路径的响应文件与 4 个对象完全相同；对象也与手工链接和历史模板相同，normalize.o 为 x86-64 ELF64 REL、无入口、无程序头，nm -u 成功且为空。
- 用 GCC `-fsanitize=address,undefined -fno-sanitize-recover=all` 将外部宿主 C 夹具、示例里的调用方和 pkgconf 路径得到的精确对象相连。每轮 97,656 种输入、314,817 项检查；含 CRLF、NUL、容量不足、边界、哨兵和失败不写。仅宿主 C 驱动插桩，LSan 关闭。
- 父版与候选同路径 `make -n -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb` 及 `make -n -j1 VERSION=dev sdk sdk-dist sdk-scope sdk-arena sdk-lines` 各 312 与 71 行无差异。旧目标 41 个文件和原模板 4 个对象不变；24 文件 sysroot 增量到 27 文件与净构建一致，复组装不重编。
- 首轮路径实验中，未加引号的动态绝对目录在 pkgconf 1.8.1 与空格路径组合下出现重复前缀；此方案弃用。另测加引号和目标相对两种方案，均可通过响应文件链接。采用后者：参数始终为 -isystem=/usr/include 与 -L=/usr/lib 加版本化库名称，路径由 Clang/LLD 的 --sysroot 解析，避免把宿主绝对目录写进参数。

仅保留结论、关键摘录和 SHA256。没有随附库、对象、完整日志或截图。
