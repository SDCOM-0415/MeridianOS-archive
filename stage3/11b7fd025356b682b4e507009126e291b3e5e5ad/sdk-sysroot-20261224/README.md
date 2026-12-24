# 3A · x86-64 静态组件交叉编译 sysroot

2026-12-24 UTC，Linux x86-64 本地容器。验证源 2bb0852107e55abe9c17c63bcbcf8421c2892f78，tree eccf959ab8eab0bbbddb7ccfcfe3d9f548371581，父 2ae58090af7916cbf485c084a66f638acf082b59。仅构建与文档；不更改 ABI、内核、旧 SDK 交付物或路线图勾选状态。

**结论：** 独立 `make sdk-sysroot` 可交付并复用原有三个库。两次干净检出、提交前预跑的 24 个文件和 4 个调用方对象字节相同。仅限宿主的静态组件工作流，不含应用启动、完整 libc、工具链或系统用户态验收。

## 复验

- GNU Make 4.4.1、Clang/Clang++ 和 LLD 19.1.7、GNU ar/nm 2.44、Rust 1.85.1 及官方 x86_64-unknown-none 目标 core；GCC 14.2.0 只用于宿主夹具。按低优先级串行运行。无 QEMU、系统构建、发布或远程 CI。
- 在两份干净源码分别执行 `make -j1 BUILD=<空构建目录> SDK_AR=ar RUSTC=/unavailable/rustc sdk-sysroot`。不生成 sdk-dist、sdk-lines 或工具缓存。只复制 sdk-sysroot 到另一个含空格和中文的路径并标记只读。新建空工作目录，按随包 `usr/share/meridian/SYSROOT.md` 完整编译和链接示例，限 Rust 使用外部裸目标 core。对照分发目录的头、库、声明、示例、目标配置及各库文档逐文件相同，新增文件为总说明。
- `clang/clang++ --sysroot ... -nostdlibinc -isystem=/usr/include -E -H` 显示仅引用本地示例头、交付的 Meridian 头和编译器内建头；`ld.lld --sysroot ... -L=/usr/lib -r -static --trace` 选用 scope.o、arena.o、bytes.o，未抽取不需要的 byte_text.o。合并的 normalize.o 与旧模板相同，ELF64 x86-64 ET_REL、有重定位、无入口或程序头，`nm -u` 成功且为空。
- 宿主用 GCC `-fsanitize=address,undefined -fno-sanitize-recover=all` 将外部 C 夹具、示例 README 的 C 调用和上述精确对象链接。只有宿主驱动插桩，LSan 关闭。每轮 97,656 个输入模式、314,817 项检查，涉及空输入、CRLF、NUL、目标太短、空间不足、65,536 边界、哨兵与失败不写。
- 八个预期拒绝均返回 1 且无相应输出：C 和 C++ 缺头、Rust 缺声明、将组件目录误作 rustc sysroot（E0463）、分别缺失三个归档、含 C++ 隐式初始化。额外对照故意不传字节库链接参数，ld -r 虽成功，nm -u 显示 memcpy 和 memset 的两个版本化引用，因此不得验收该对象。
- 同一路径父版与候选 `make -n -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb` 及 `make -n -j1 VERSION=dev sdk sdk-dist sdk-scope sdk-arena sdk-lines` 分别为 312 和 71 行，逐字节相同。旧目标真实增量重建的 41 个文件与模板 4 个对象不变。之后两次组装 sysroot 只复制文件，不重新编译、归档或调用 Rust，均匹配干净交付。
- 首轮预跑的外部检查只预期了 C 的 scope.h，漏列 lines.c 第 2 行显式包含的 arena.h。保留原始失败及修正差异摘要；仅修正外部预期后在原目录复测通过，未改变产品源码。正式两轮均使用修正后的断言。

关键摘录及所有本批次日志的摘要见同目录表格。仅存文本，不含测试程序、归档库、对象、镜像、截图或整份日志。
