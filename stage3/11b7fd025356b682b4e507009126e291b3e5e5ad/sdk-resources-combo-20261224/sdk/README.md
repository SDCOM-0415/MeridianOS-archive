# 3A-4 · S3-SDK 可复制的三语言静态组件

2026-12-24 UTC，本地 Linux x86-64 容器。提交 8cd44e2f9f475bcfaff95212740effd7a447d0ef，tree 78d40ac094460dc64c36fa078d005f4152fb9466，父 334083267e2ce6eaa623a42b382d1725c016e603。对应 docs/roadmap.md「S3-SDK：原生开发工具包与 Shell」的工程模板与初始化、清理约定前置。只改独立构建目标、示例目录和文档，不改系统、公用头或勾选状态。

- GNU Make 4.4.1、Clang/Clang++ 与 LLD 19.1.7、GNU ar/nm 2.44、GCC/G++ 14.2.0、Rust 1.85.1。C/C++ 目标 x86_64-unknown-none-elf，Rust 目标 x86_64-unknown-none。官方目标组件 SHA256 为 2c0089a7c495093801bb0b6edce9e36606ad797d9fdca8f0b9c20d020dc9560f。首次仅提取 core 与 compiler_builtins 导致 E0463；从同一已核对组件补齐 rustc_std_workspace_core 后通过，不更换目标。trial2 为加入最终链接检查前的预跑，正式结论以 sdk1-a/b 为准。
- 两个干净检出各生成 14 个交付文件，复制到含空格的独立目录再构建。交付文件与 4 个对象均逐字相同。normalize.o 是 5,200 B ELF64 x86-64 ET_REL，入口 0，无未解析符号、构造/析构表、动态段或解释器。11 个全局定义中 8 个为原有库函数，3 个只属于模板。README 的 C 调用者也按裸目标独立编译、再次静态合并，两轮散列相同且无未决符号。
- 每个干净检出均用两个 Linux 宿主程序复核。其一直接链接实际裸目标对象，只对 C 测试调用者插桩；其二用 C/C++ ASan/UBSan 与宿主 Rust 重建并跟踪回调顺序。Rust 与交付对象未插桩，LSan 关闭。每个程序穷举 0 至 7 字节的 97,656 个输入（x、CR、LF、NUL、0xff），含各类容量与 65,536 字节边界，共 314,817 次模型比对，另测 README、空指针与超长输入。CRLF/CR 转 LF；NUL、目标过短、暂存区不足均不部分写入。检查源与哨兵不变，预留区先填零再重置，未预留区不变。仅在宿主追踪版模拟真实重置后再报告错误，验证工作失败保留主因，工作成功后清理失败不撤销完整输出。
- 三个独立副本分别置空字节归档、指定 NM=false、指定 RUSTC=false，均按预期被拒（make 返回 2），无残缺最终对象。首例验证只做 ld.lld -r 不足以保证完整性。另在相同路径与父版逐字比较默认 all/check/iso/usb、原有 sdk/sdk-arena/sdk-scope 的 make -n 输出，均未变。
- 仅证明工程可复制、静态合并与宿主语义；未启动 QEMU、未在 Meridian OS 运行用户进程，不是完整运行时、进程入口、系统调用或新增公共 ABI。只保留文本结论、关键行和摘要，不含工具、归档库、目标文件或其他产物。

## 验证命令

每份源独立执行第一段，第二步 RUSTC 指向带上述官方目标的 1.85.1。第二段为本地外部验证命令，不在主仓。

```sh
make -j1 BUILD="$out/output" SDK_AR=ar RUSTC=/unavailable/sdk-rustc sdk-lines
cp -a "$out/output/sdk-lines" "$out/copied lines"
cd "$out/copied lines"
make -j1 RUSTC="$BARE"
make -q RUSTC="$BARE" out/normalize.o
readelf -h -SW out/normalize.o; nm -u out/normalize.o; nm -g --defined-only out/normalize.o
```

```sh
nice -n 19 bash tools/complete.sh sdk1
nice -n 19 bash tools/unchanged.sh
```
