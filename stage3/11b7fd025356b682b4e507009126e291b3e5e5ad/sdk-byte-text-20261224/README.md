# 3A · S3-RUNTIME-1 字节库增量

2026-12-24 UTC，本地 Linux x86-64 容器。提交 abb68f0ce74fa843f4441b5da660ac0ecad15e7d，tree fb61b0c5705f6eabc2c5443056fc6c35861bbe51，父 2d36d63e049cd6bb07639a8d7fc70a2e19671850。只扩展已有 make sdk / sdk-dist，未新增构建开关，不改系统和里程碑勾选。

- 原有 4 个版本化函数、能力掩码、abi.h 和 bytes.o 不变。在同一独立静态库新增一个成员 byte_text.o，提供 meridian_memmove_v1、meridian_strcopy_v1。后者先限长查找 NUL，再检查容量并整体移动。允许左右重叠，失败不写目标，不补齐尾部，长度不含 NUL。仅处理字节，不验证编码或任意指针是否可访问。归档 1,530 → 3,806 B；旧模板不会拉入新增成员。
- 两个干净检出生成 SDK，再复制到含空格的独立目录。各自提取随包文档中的 C17 去标记、C++17 加标记、Rust no_std 移除已消费前缀示例，另以 Rust 调用 C 的结构体返回接口。4 个裸目标调用者分别和合并后均为 ELF64 x86-64 ET_REL，无未决符号。两轮及预跑的 5 个交付文件、9 个裸对象和 4 个模板对象散列分别相同。
- 每轮各运行两份 Linux 宿主模型：直接链接实际裸目标合并件，只有 C 驱动插桩；另以 C/C++ ASan/UBSan 与宿主 Rust 重建。Rust 未插桩，LSan 关闭。各模型 40,425 种移动（真重叠向左、向右各 8,924 种）；C 和 Rust 两个入口各 617,400 种复制，与初始快照对照：成功 178,360、目标不足 89,180、未终止 349,860。另测空指针、0 容量测长、空串、失败优先级、SIZE_MAX 上限提前遇 NUL、1 至 65,537 字节的 25 个紧边界分配、含二进制零的 Rust 压缩与失败时目标及哨兵不变。
- 同目录由父提交增量升级、单独强制重编 byte_text.c，均与干净交付一致。原 bytes.o 与旧模板的 4 个对象逐字不变；最终 normalize.o SHA256 仍为 275ea7ce7b3d32c286daa92c582d61f3b0ff854a0ccfdc049b93f9bc2f6a4e27。故意用旧归档链接新调用者时 ld.lld -r 允许留下两个未定义扩展符号，显式 nm 检查拒绝；配套新归档全部解析。
- 同路径 make -n 对比默认 all/check/iso/usb 及独立 sdk-arena/sdk-scope，计划逐字相同。仅为 SDK 字节接口前置，不是完整 libc、系统调用或启动入口；未启动 QEMU，未在 Meridian OS 用户进程执行。只留文本、关键行和散列，无归档库、目标文件或编译缓存。

## 环境与命令

GNU Make 4.4.1、ar 2.44、Clang/Clang++/LLD 19.1.7、GCC/G++ 14.2.0、Rust 1.85.1。C/C++ 交叉目标 x86_64-unknown-none-elf，Rust 目标 x86_64-unknown-none；同版官方目标组件 SHA256 为 2c0089a7c495093801bb0b6edce9e36606ad797d9fdca8f0b9c20d020dc9560f。sdk/BUILDING.md 随包给出目标编译与静态合并命令。夹具在仓库外；下列后两行是本地验证记录，不是主仓命令。

```sh
make -j1 BUILD="$dir/build" SDK_AR=ar RUSTC=/unavailable/rustc sdk-dist sdk-lines
make -j1 -C "$dir/copied lines" RUSTC="$BARE"
ld.lld -r c.o cpp.o rs.o rs-copy.o "$SDK/lib/libmeridian_bytes_v1.a" -o combined.o
nm -u combined.o
nice -n 19 bash tools/clean.sh
nice -n 19 bash tools/paired.sh
```
