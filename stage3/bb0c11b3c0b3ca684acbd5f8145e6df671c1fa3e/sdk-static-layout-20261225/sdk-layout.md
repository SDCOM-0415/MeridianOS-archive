# 3A · 三语言 SDK 的静态 ELF 布局（仅宿主）

2026-12-25 UTC，源 `bb0c11b3c0b3ca684acbd5f8145e6df671c1fa3e`，tree `044a13a93659e094ff9d7984d0dce35bf44309e4`，父 `e63712e968fea767377ffd2518f86e8dabe2260a`。Linux x86-64 容器，GNU Make 4.4.1、Clang/Clang++/LLD 19.1.7、binutils 2.44、pkgconf 1.8.1、rustc 1.85.1、Python 3.13.5。无虚拟机、设备或图形输出。

## 复核与结果

- 两个干净目录分别执行 `make -j1 VERSION=dev RUSTC=/unavailable/rustc SDK_AR=ar sdk-sysroot sdk-dist sdk-lines`，交付时不需要 rustc。对照父版，sysroot 由 32 件变 33 件，只新增 `layout.ld` 并更新 `SYSROOT.md`；sdk-dist 13 件、sdk-lines 23 件的内容不变。`make -n -j1 VERSION=dev all check iso usb` 计划与父版一致，干运行本身不算产品构建。
- 各复制一份 sysroot 至带空格与中文的只读目录，在源码树外照抄 `sdk/SYSROOT.md` 三段命令，替换目录和 Rust 裸目标组件位置。原 `normalize.o` 逐字不变；单独用 `-fpie` 编译 C、C++，保留 Rust 裸目标 `fold.o`，静态合并，`nm -u` 无输出。最终 `ld.lld -m elf_x86_64 -static --orphan-handling=error --fatal-warnings --defsym=MERIDIAN_LAYOUT_ENTRY=example_lines_v1 -T "$TARGET/layout.ld" layout-input.o -o lines.layout`，去执行位后以 `readelf -W -h -l lines.layout` 检查。
- `rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=2 -C relocation-model=pic src/arch/x86_64/early_elf.rs -o parser.o`，`gcc -shared -Wl,--no-undefined parser.o -o parser.so`。本地调用未改动的 `os_early_elf_plan_v1`，从错开一字节的缓冲区读取成品，与独立的 ELF 头、程序头字段及页数计算比较。不加载布局中的代码。
- 每轮通过 6 次计划检查：文档产物和 C 复核为同件，另选模板的 C++、Rust 函数地址，加最小 C 组件和 65,536 B 上限。两种 ET_REL 均得到全零计划。两次构建的 26 份本地对象及布局逐字一致。三语言布局均为 8,234 B，R 240 B，RX 4,138 B，合计 3 页；三者仅入口字段不同。无节表、解释器或额外尾部数据。
- 每轮 12 次预期拒绝：65,537 B、缺少入口、未定义入口、常量入口、原组件的绝对 32 位引用超出范围、可写数据、BSS、TLS 及零初始化 TLS、隐式构造表和析构表、未解析外部调用。逐项核对链接失败及无输出。65,536 与 65,537 的常量段均占到 57,521 B，代码段分别 4,096 与 4,097 B；后者报 `SDK layout exceeds 64 KiB`。

## 失败与边界

早期草稿的严格孤立节检查误拒 LLD 内部符号表、字符串表；最终为内部非装载表逐项声明，不放宽孤立节检查。试选模板并未引用的十进制转换符号时链接按预期拒绝。外置验收驱动前三轮分别因传入相同路径、断言误匹配缺入口的报错文字、空构造函数被编译器优化掉而中止。第三轮实际上没有生成 `.init_array`，故未被链接器拒绝；改用有外部调用的构造和析构函数并先核对输入节。最终两轮完整复跑均通过，冻结后的源码未变。摘要见 [sdk-layout.tsv](sdk-layout.tsv)。

这只证明自有无可写静态数据组件的离线格式互操作。入口字段指向已有、需要调用者传参的普通函数，不是进程启动或退出协议。未执行任何生成的 ET_EXEC，未替换早期镜像，未改装载器、内核或登记里程碑完成。

## 产品构建独立复核

用固定工具归档 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，`LC_ALL=C TZ=UTC nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`。紧凑版附加 `RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1`。默认和紧凑各通过 23 项检查；逐字节对照父版，两种配置分别核对正常和 Live PE、两份 PDB、BIOS 磁盘、ISO、USB，共 14 项完全相同。默认 BIOS Live 1,019,904 B，紧凑 1,031,680 B，均与父版相同。没有新增客机、USB 或真机运行：本次产品二进制相同不等于运行了生成的 SDK 预览。

独立重放文档的前两段命令，第一次因固定工具链仅带 UEFI 与宿主目标，缺少 `x86_64-unknown-none` 的 `core`，以 E0463 中止，未链接。用已校验 SHA 的官方 1.85.1 裸目标组件配置 Rust 工具链后，从新的源码树外目录复跑通过，复制目录保持只读，8,234 B 的 `lines.layout` SHA 与双方验收一致，权限 0644，仅以 readelf 检查，未运行。
