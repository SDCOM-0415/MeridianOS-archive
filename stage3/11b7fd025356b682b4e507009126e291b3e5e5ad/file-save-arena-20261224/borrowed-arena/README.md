# 3A-4 · SDK arena 的 Rust 借用接口

2026-12-24 UTC，本地 Linux x86-64 容器。提交 2ae58090af7916cbf485c084a66f638acf082b59，tree 6983a1ff1009860d9bb04b3a02e1a5f72c6ddad6，父 abd7d4034b5db17d9962cc559c67c078d2ee031d。只在独立 sdk-arena 提供基于 core 的 Rust 借用接口与文档。不修改 C、原始 FFI、系统源或勾选状态。

- Arena::new 借用已初始化的独占字节存储，alloc 通过唯一的私有游标调用 C v1，核对初始状态、分配前后的游标、长度、返回地址与对齐；多个成功切片互不重叠。切片的借用受 Arena 限制，reset 必须独占访问，重置和释放封装都不擦除字节。没有公共裸指针出口或自定义 Send/Sync 实现，切片本身按 Rust 正常规则使用。封装内部依赖配套的 C 归档，不保证替换任意外部实现后的正确性。
- 两份干净检出，分别复制到含空格的独立目录。5 个交付文件、6 个裸目标输入和静态合并对象与提交前候选逐字一致。C 头、原始绑定、原有 3 个版本化函数及归档与父版相同。借用示例、原始调用示例、成对模型均静态合并到 ELF64 x86-64 ET_REL，入口和程序头均为 0，nm -u 无未决符号。
- 每轮禁止调用方使用 unsafe 的 Rust 宿主程序核对说明书示例、空/过短/过大缓冲区、256 次双借用、失败不消费空间、重置与释放后再借。另用 C 驱动跑两遍 33,192 对分配：其一直接链接裸目标合并对象，其二以宿主 Rust 重建并对 C 实现插桩。两者都对 C 驱动启用 ASan/UBSan；Rust 与原归档未插桩，LSan 关闭。2 对无效初始容量；余下 66,380 个请求中 20,363 成功、18,618 参数无效、27,399 容量不足，其中 3,245 对同时成功。包含大小和对齐边界、错误不写、哨兵、重置后整段复用、实际起始偏移。
- Rust 编译器按预期拒绝 9 种错误用法：仍使用借出切片时 reset、重借原缓冲、切片逃逸、提前移走封装、访问私有游标，以及要求 Clone、Copy、Send 或 Sync。逐项检查实际错误号和无输出；不执行负例。
- 初始预跑的两种宿主程序基址模 4096 分别为 2368、32，成功数 21,957 与 20,675 不同，均符合各自的实际地址模型。正式夹具将两者的基准对齐都设为 4096，同时保留 1 至 63 字节不同偏移，结果一致。旧裸示例初跑有 8 条未使用声明警告；仅公开示例中的原始声明模块，候选三份示例以 -D warnings 通过。
- 同路径默认 all/check/iso/usb 以及 sdk、sdk-dist、sdk-scope 的 make -n 计划相同，sdk-lines 仅多出在 sdk-arena 中暂存封装的两行命令。父版原目录增量升级与干净交付相同，单独刷新 arena.rs 只复制一次、不重编库。未启动 QEMU，也未验证 Meridian OS 用户进程、全局堆、完整运行时或并发分配。

## 环境与命令

Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2.0、GNU ar 2.44、GNU Make 4.4.1。Rust 裸目标 x86_64-unknown-none，官方组件 SHA256 为 2c0089a7c495093801bb0b6edce9e36606ad797d9fdca8f0b9c20d020dc9560f。示例取自随包 ARENA.md；末两行是仓库外的本地验证记录。只附文本，不附编译产物或夹具。

```sh
make -j1 BUILD="$d/build" SDK_AR=ar RUSTC=/unavailable/rustc sdk-arena
"$BARE" --edition=2021 --crate-type=lib -C panic=abort -O --emit=obj --target=x86_64-unknown-none -D warnings caller.rs -o caller.o
ld.lld -r caller.o "$SDK/lib/libmeridian_arena_v1.a" -o caller-linked.o
nm -u caller-linked.o
nice -n 19 bash tools/clean.sh
nice -n 19 bash tools/paired.sh
```
