# 3A · 可重定位静态组件的宿主目标配置

2026-12-24 UTC，本地 Linux x86-64 容器。源 abd7d4034b5db17d9962cc559c67c078d2ee031d，tree d6917ba9c205f943bd5d769b084353273d303a68，父 abb68f0ce74fa843f4441b5da660ac0ecad15e7d。只改 SDK 组件配置、交付规则、三语言模板构建与文档；不改内核、公用头或里程碑勾选。

- 两个干净检出分别交付 sdk-dist（9 件）、sdk-lines（18 件），各自复制至含空格路径。两处 share/meridian/targets/x86_64/ 的 clang.rsp、cxx.rsp、rustc.rsp、component.ld 均与源文件一致。实际编译随包示例、行尾组件及调用者，不依赖原仓库路径。预跑和两次干净构建的 9 个发行文件、12 个调用者与合并对象、4 个行尾模板对象摘要一致。
- 每轮检查 8 个静态合并结果：C 去标记、C++ 加标记、Rust 压缩、Rust 结构体返回、前三者合并、四者合并、行尾模板、模板再合并 README 中的调用者。全部为 ELF64 x86-64 ET_REL，入口值与程序头数量均为 0，保留重定位、符号表，nm -u 无未决符号。没有动态段、解释器或所检查的隐式构造表。父版 bytes.o、byte_text.o、三个归档、四个行尾模板输出均逐字不变。normalize.o 仍为 5,200 B。
- 每轮用 Linux 宿主测试程序分别直接链接裸目标合并件、以 C/C++ ASan/UBSan 加宿主 Rust 重新构建。第一种只插桩 C 测试驱动；Rust 和交付组件未插桩，LSan 关闭。每种模式均通过 40,425 个移动、C/Rust 各 617,400 个限长复制比对，以及 97,656 类行尾输入的 314,817 个比对、失败回滚与边界。追踪版还验证逆序清理及清理失败保留工作错误。
- 负对照不执行：5 组初始化/清理数组与其后缀、.init 和 .fini 共 12 个非空节，逐一被 LLD 明确拒绝。另将含自动构造的 C++ 单元并入临时模板，构建拒绝；空字节归档、NM=false 和 RUSTC=false 也均拒绝。4 份复制件 make 均返回 2，无最终对象。只约束已链接的已列节，不声称检查任意自定义节或所有运行时依赖。
- 同路径父版与候选默认 all/check/iso/usb 及 sdk/sdk-arena/sdk-scope 干运行计划相同。原目录升级交付与净构建相同。逐个用 make -W 强制参数依赖变化：clang.rsp 只重编 C、C++，cxx.rsp 只重编 C++，rustc.rsp 只重编 Rust，component.ld 只重链；都重得同一结果。

这是供后续链接的组件，不是可执行程序、完整运行时、sysroot 或 S3-USER 验收。没有指定装载地址、生成进程入口、执行客机程序或启动 QEMU。只留文本结论与散列，没有二进制、归档包或缓存。

## 复核命令

GNU Make 4.4.1、ar 2.44、Clang/Clang++/LLD 19.1.7、GCC/G++ 14.2.0、Rust 1.85.1。C/C++ 目标 x86_64-unknown-none-elf，Rust 目标 x86_64-unknown-none（官方组件 SHA256 2c0089a7c495093801bb0b6edce9e36606ad797d9fdca8f0b9c20d020dc9560f）。交付与合并方式见 sdk/BUILDING.md；最后两行是仓库外的本地验证记录。

```sh
make -j1 BUILD="$dir/build" SDK_AR=ar RUSTC=/unavailable/rustc sdk-dist sdk-lines
make -j1 -C "$dir/copied lines" RUSTC="$BARE"
TARGET="$SDK/share/meridian/targets/x86_64"
clang @"$TARGET/clang.rsp" -std=c17 -I"$SDK/include" -c buffer.c -o c.o
clang++ @"$TARGET/clang.rsp" @"$TARGET/cxx.rsp" -I"$SDK/include" -c buffer.cpp -o cpp.o
MERIDIAN_SDK_DIR="$SDK" "$BARE" @"$TARGET/rustc.rsp" buffer.rs -o rs.o
ld.lld -m elf_x86_64 -r -static -T "$TARGET/component.ld" c.o cpp.o rs.o "$SDK/lib/libmeridian_bytes_v1.a" -o docs.o
readelf -h -S -r docs.o; nm -u docs.o
nice -n 19 bash tools/clean.sh
nice -n 19 bash tools/paired.sh
```
