# 3A-4：独立登录服务 ELF 与缺少受信交接时的拒绝

- 日期：2026-12-26 UTC。主仓提交：`3dd460d393b31f8cd0383c11cb19739a0e578294`。基线 `712492003a7b64a41a6edd3e589e2b19767388d4`，独立候选树 `96a0bcc7b6f77c0ff70bb910c68bb21b39675844`，补丁 SHA-256 `93c83a37ee43dcf1ae91d6bf25f39b305d5e46385d9b74c3352aea669c060081`。仅记录该树及下列前序自测，不代替后续集成或来宾验收。
- Linux x86-64 容器，GNU Make 4.4.1、Rust 1.85.1（另备 x86_64-unknown-none core）、Clang 和 ld.lld 19.1.7、GCC 14.2.0。仅正常软件构建和宿主契约测试。未启动 QEMU、KVM 或任何来宾，未挂载或写入磁盘映像，没有截图、介质或运行包。未使用真实账户、密码、凭据或密钥。
- **结论：** 已生成具备 D-028 入口的独立静态 `/sbin/logind` 候选程序。真实启动 ABI 没有受信登录交接，完整的启动记录、通道和可用时钟也不能换取登录权限。宿主入口联调确认此时退出 5，不读终端、不发送就绪、不创建子项、不回退维护终端。没有生产认证方、受保护终端、账户与凭据库、会话发布及撤销方。**不是实卷启动、来宾就绪、认证或普通用户登录证明。**

## 构建与正反例

1. 干净检出上述基线，`git apply --index --check`、`git apply --index`、`git diff --cached --check`、`git write-tree` 均通过；核对本次涉及的 17 处文档链接或锚点。主仓仅变更 Makefile、BUILD.md 及 src/user/logind 下的 lib.rs、native.rs、native.mk、README.md。默认目标仍为 all，未改变系统镜像的依赖。
2. 在两份独立目录各执行 `make -j4 BUILD=<out>/build native-logind native-init`，本机另指定带目标 core 的 `RUSTC="rustc --sysroot=$BARE"`，相同输出用 `cmp` 核对。其一另在同一 BUILD 目录构建 `native-storage-services native-mrdsh`，五项均可单独生成。独立登录程序为 0444、14,258 字节，SHA-256 `3a462155868b84dfff0376db7fc9d62eb092ab8dcc9646b9643ffad869b5134f`，未在宿主执行该 ELF。
3. `readelf -hW -lW` 和实际内核 `os_early_elf_plan_v1` 均接受：R、RX 两段，共 4 页，入口 0x8000001000，无节表。每个截短长度、附加尾字节及 30 种头表变体均拒绝。另用 `ld.lld -m elf_x86_64 -r -static -T sdk/targets/x86_64/component.ld --gc-sections --fatal-warnings --undefined=_start --defsym=memcmp=meridian_memcmp_v1 --defsym=memcpy=meridian_memcpy_v1` 合并同一组入口、SDK、Rust 对象与两库复查，`nm -u` 为空，保留 open_installed、poll、stop、drop、Deployment::validate、Name::parse；`objdump -d` 核对入口的第三个私有参数明确置零及 D-028 EXIT。
4. `ASAN_OPTIONS=detect_leaks=0 bash host/test.sh <新输出目录>`。对登录进程原始裸目标 Rust 对象及两个库另作部分链接，替换的是寄存器传输，不链接进程汇编入口。实际 SDK 启动包生成/解析、init.c、内核 native_abi.rs 和 early_elf.rs 参与。GCC -O2 ASan/UBSan（仅宿主 C 部分，不含泄漏检测）和 Clang -Oz 各 7,639 例，结果一致。覆盖启动块全部 22 字节各 255 种单字节变化、额外普通姓名或环境、完整 4096 字节参数块、非零私有参数、句柄冲突、能力与 PID 不符、时钟边界、短写和无效返回。控制通道覆盖精确停止、7 字节各 255 种变化、长度、取消、错误状态和错误携带数值。
5. `init.c` 的宿主联调**仅模拟前两项依赖的就绪和寄存器传输**。init 为第三项真实打包，内核编解码器生成其子启动记录。登录入口无受信交接，退出 5，未发消息；监督者未获登录就绪，退出 9，逆序收取三项。不是五个来宾进程一起运行。
6. `bash host/core.sh <新输出目录> <既有登录核心宿主夹具 logind.rs>`，复用上批主仓 `6ff04818` 对应夹具（SHA-256 `412ae375814fab162ca833197535267c062ecfbb5a9f1d57d17afd1ef24d3db1`）并仅在临时位置追加 extra.rs。Rust O0/O3 分别 10/10，含原单终端核心两种合成 HOME 布局各 1,024 次请求/清理、新增无交接拒绝、暂停期间停止、清理未决、原失败不能改报成功。外部安全 Rust 直接构造 Installed 的编译负例在两档均按预期报 E0451。此处模型只验证库内状态，不是生产认证方，未接入进程入口或发送 IPC。

两档 C 宿主关键输出一致，Rust 两档各通过：

```text
ELF_PLAN bytes=14258 entry=0x8000001000 loads=2 pages=4 R=840 RX=10162 rejected=14289
INIT_HOST model_mount_device=2 login_exit=5 init_exit=9 login_send=0 init_ready=0 reverse_wait=3
LOGIND_HOST_PASS cases=7639 calls=7786 blocks=5610 stops=1785 controls=1904 writes=2012 malformed_replies=28 reads=0 sends=0
A+B: 2048 synthetic cycles, 2048 checked releases; no secrets, KDF, guest or disk
test result: ok. 10 passed; 0 failed
```

## 前序问题与范围

前序基线 `81719fba37b37c90945fa18de914a421ae02a5cd` 的初版在严格链接时报 `slice_start_index_len_fail` 和关联的 `.data.rel.ro`；将错误流短写后的切片改为有界 get 后通过，未放宽布局或替换 panic。首次 GCC 宿主运行在 LeakSanitizer 退出检查时报环境错误 `LeakSanitizer has encountered a fatal error`；后续仅禁用泄漏检查，ASan 和 UBSan 仍开启，未验证泄漏。初版负例脚本错误地要求 rustc 只报一条 E0451，实际三个私有字段各一条；改为核对所有错误均为 E0451 且涉及三个字段后重跑通过。主仓程序未为测试开放回调。未运行默认内核/镜像、双固件、来宾会话或正向生产提供方路径。

## 完整原始日志摘要

不提交完整日志、中间物、可执行文件或测试包。

| 记录 | 结论 | SHA-256 |
| --- | --- | --- |
| build-1 | 初版严格链接失败，见上 | `a84d769759fe63017d623e54e87565b320feb1a71c17e7825de23f23b6ea8a54` |
| build-2 | 修正切片后初版通过 | `abac9928a38cfafe485edea9f032dcaf21be94a97c8ebeefd7cfa8b81bf560e0` |
| build-3 | 前序版本加固后构建通过 | `86f795636fa574179ca50fb29fca2ef11eff265dffbdb8315c10e6ec66a17fb8` |
| link-check | 前序宿主部分链接及符号核对通过 | `19c292ea55869c5b86d258b7b5f25c6216bcbf1a471579def02e00242348de8a` |
| host-1 | LeakSanitizer 环境错误 | `d713a7ddfc1f482ac453b33560c1a3dc85db773c766f3818f3596f9831182c3a` |
| host-2 | 关闭泄漏检查后两档通过 | `2d407abc9a254fd309e87346ae5df5c3f0ab9dba2122bd93b30a1bbddc8a0c5b` |
| core-1 | 负例条数预期错误 | `b5817f2d5c1ed4b8a89430f8d0fa30b1012343a77404e0aa089855eee2644837` |
| core-2 | 修正夹具后两档通过 | `3a5c9a8da55c8620a510c2f1e4a1d40211ac7c69873534c7b7c9824be4c7a95c` |
| candidate-host | 最终基线两档宿主及五项构建通过 | `8fe0900a0c05f0f58fa6926f4c125f32cd57342a0d1e52e77ce59c43da7c7149` |
| replay-index | 独立重放、树及文档通过 | `bf5e95ff07c7699a4b5dda24505c3c529010cc6092f6fcaedade142aad82a74f` |
| replay-host | 干净重放两档宿主通过 | `e5471e3a72a061cdaf33d39713af1dcaf48420560b7d03c0aa8647f29fb90a8c` |
| replay-core | 干净重放两档 Rust 核心通过 | `619460063e9e8f1005c34487b3ad21057a540cc91312fe7d12c3f3c42c88b5e8` |
| audit | 符号闭合、入口、默认目标及两份 ELF 一致 | `94376efe3d94f3ffadedceb7f09785ae4a456e77fabb264ce33630ec28d5d50c` |
| 独立集成复核 | 同一重放树另跑宿主验收脚本通过，ELF 摘要一致 | `426f85a6de34ad03eb3d6fad339280ef05ba851982854fd89b796db9be7afa49` |
