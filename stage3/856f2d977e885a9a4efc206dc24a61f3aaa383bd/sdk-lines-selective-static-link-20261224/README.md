# 3A-4 S3-SDK：三语言行尾转换模板按需归档

2026-12-24 UTC；主仓 856f2d977e885a9a4efc206dc24a61f3aaa383bd。受验候选 5f162ba46fa7140c9f81cdecc988539303097b9d，树 4af660dfa82b1ca401109056449fe0e1dda93a16。基线 7388edce7a6706823eafbfc0238c13c24d0310de（本地 30db3964435f119dc4cd7483f85d2cf78adbfa50 同树 df9f06951d46485839e46053b8f3dd0f6c058ed9）。变更仅模板 Makefile、模板说明、BUILD 和路线图原条目。日志与关键文件 SHA-256 见 checks.tsv。

**结论：原有教程各自可用。两份已合并对象都带入相同字节库时会重定义。新归档只带模板自身，两个组件可共用一份 SDK 实现。** 只验证静态链接，不运行产物，不涉及系统镜像、启动、QEMU、用户态入口、运行时语义或阶段验收。

环境：独立 Linux 6.18.64 x86-64 容器；GNU Make 4.4.1、Clang/Clang++ 与 LLD 19.1.7、GNU ar/nm/readelf 2.44、llvm-ar/llvm-nm 19.1.7、pkgconf 1.8.1、Rust 1.85.1。原有官方 x86_64-unknown-none 组件 SHA-256 2c0089a7c495093801bb0b6edce9e36606ad797d9fdca8f0b9c20d020dc9560f；复核已提取的 core、compiler_builtins、rustc_std_workspace_core 与对应成员逐字相同。未新增下载或使用宿主目标替代。C/C++ 与 Rust 用模板原有响应文件。

## 复核命令与关键结果

- 基线先运行 `make -j1 RUSTC=false sdk-lines sdk-dist sdk-sysroot`。在完整副本照 sdk/examples/lines/README.md 构建 `out/normalize.o` 和两个 C 调用者。另按 sdk/BUILDING.md 的 C、C++ 和 Rust 代码独立构建字节组件 `combined.o`。两种组件各自 `nm -u` 均空。以同一模板配置合并 `caller.o out/normalize.o combined.o`，预期拒绝，不产生冲突对象：

```text
ld.lld: error: duplicate symbol: meridian_memcpy_v1
ld.lld: error: duplicate symbol: meridian_memset_v1
ld.lld: error: duplicate symbol: meridian_memcmp_v1
ld.lld: error: duplicate symbol: meridian_strnlen_v1
```

- 两份候选干净目录各运行 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 SDK_AR=ar RUSTC=false sdk-lines sdk-sysroot sdk-dist`。默认 sdk-dist 与原版相同，sysroot 只更新模板说明。四份中文、空格路径副本分别执行：A `make SDK_AR=false`（无模板归档），再 `make library`；B `make -j2 all library`；C `make -j1 library`；D `make library SDK_AR=llvm-ar NM=llvm-nm`。实际 Rust 编译均使用上述裸目标。四轮归档均为 5,556 B，逐字相同；`ar t` 成员依次为 lines.o、input.o、lifetime.o、fold.o，`ar p` 逐个与对应对象对比相等。四成员只定义四个 example_lines 符号，均未定义 SDK 实现。4 个对象与 7,256 B 的 normalize.o 保持基线字节不变。无修改重建不会再次调用工具。未测试多个独立 make 进程同时写同一输出目录。
- 执行新增 README 的完整示例，再将模板头与归档、所需 SDK 文件复制到四份外部接收工程，不调用 Rust。下例 `caller.o` 来自 convert 示例，`combined.o` 是上面的独立字节组件。

```sh
set -e
T=share/meridian/targets/x86_64
clang @"$T/clang.rsp" -std=c17 -Iinclude -c caller.c -o caller.o
ld.lld -m elf_x86_64 -r -static --trace -T "$T/component.ld" \
    caller.o combined.o libexample_lines_v1.a \
    lib/libmeridian_scope_v1.a lib/libmeridian_arena_v1.a lib/libmeridian_bytes_v1.a -o mix.o
readelf -hSW mix.o
nm -g --defined-only mix.o
missing=$(nm -u mix.o)
test -z "$missing"
```

- 每轮 7 组均得到小端 ELF64 x86-64 SysV ET_REL，入口、程序头数和未解析符号数均为零，无重复全局定义或隐式构造表。独立 C 调用 5,376 B（不带 input.o、start_data.o）；参数 C 调用按需带入二者；C++ 调用同时核对布局与版本；仅字节组件不带入任何模板成员；上例 7,576 B、17 个全局定义，trace 只抽取 lines、lifetime、fold、scope、arena，未重复抽取字节库；直接并入三个未闭合的字节调用者只抽取一次 bytes.o；两种入口与 C++、字节组件同时使用时 22 个全局定义。每轮另省略必要的字节库，`-r` 仍可生成对象，但 nm 报 `U meridian_memcpy_v1`、`U meridian_memset_v1`，按教程拒绝交付。
- 另用 sysroot 教程的 `pkgconf --env-only --static --cflags` / `--libs` 与 `--sysroot` 组合，三包主版本和两项扩展版本均为 1，要求 bytes ≥ 2 被拒；两种组合与手动链接逐字相同，sysroot 未变化。
- 15 组负向均令 `make -j1 library` 返回 2。新目录分别指定 SDK_AR=false、无操作工具、部分写后退出 42、漏成员、多成员、乱序、列表输出后退出 43；另有 RUSTC/NM/LD_LLD 失败、缺 scope、空字节库、scope ABI 改为 2、加入隐式构造。分别由工具状态、成员清单、闭合检查、静态断言或 `SDK components require explicit initialization and cleanup` 拒绝。最后一组在有旧归档时令归档工具失败，原件逐字不变；带额外成员的残留临时文件不污染重建。无失败组发布半成品或残留临时归档。只覆盖上述受控故障，不验证任意第三方工具可信性。
- `git diff --cached --check`、两份源文件对照、变更链接与文档围栏检查通过，无勾选变化。
