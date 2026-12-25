# S3-PROC：部分准入后按真实样本 ID 消费退出摘要

2026-12-25 UTC。主仓 `1a539838c3fcde16e4cd054a442de531a982df00`。本次独立验证使用 `1e726a0d2b9a16a7e52144fcf753712ca831715f` 的同内容树 `44aa43eb95ebabc0d9e66f7b85c9eabf78cc8858`（本地 `c4260c441fe5c513cf389ab7465c255871dd8f8c`）。单独应用候选 `ea7ba23fdff32a6395fce9b601a72335cd0b56eb`，tree `b273d2c653ea2addbf50ddd690c9bdf6b9bf00a1`。正式整合树若不同，另附复验。

开发配置的控制台启动者以本次启动内不复用的样本 ID 记录发送位；原观察端按本轮循环序号读取。首轮 ID 1 可用，第二份映射因资源不足未准入；随后同一受信启动入口重新调用时，只有 ID 2 能成功准入，它位于本轮第零项。即使发送者已正确退役，原观察端也会漏收这条摘要并误报额外消息。修复只统一 `src/kernel/early_proc.c` 中发送和收取的位选择，保留范围检查、单次收取、退出状态比对、退役和资源限额；不新增自动重试或启动入口。现有产品开机只调用该入口一次，不声称日常启动已触发这个问题。

## 复验

Linux x86-64 容器，C locale、UTC、umask 077，Rust 1.85.1、GCC 14.2、Clang/LLVM 19.1.7，单任务。实链 Rust 退出账本、C 启动者，IPC 开启时实链 Rust IPC（带事件和发现配置，未订阅事件）。宿主台架提供合成的内存、时间外部状态、线程身份和硬件返回；不执行用户程序，不接任何磁盘，不自称客机或用户态验收。无运行截图。C 采用 GCC ASan/UBSan（禁用泄漏检测）和独立无插桩 Clang，Rust 未插桩。

```sh
# 从相应源码根目录执行。H 是本次独立宿主夹具的目录。
CC=gcc nice -n19 bash "$H/check-compact.sh" "$(mktemp -d)"
CC=clang nice -n19 bash "$H/check-compact.sh" "$(mktemp -d)"
# 两树分别在 IPC_ENDPOINTS=0 和 1 下执行
nice -n19 make --no-print-directory -B -j1 VERSION=dev EARLY_RUN=1 IPC_ENDPOINTS=1 build/obj/src/kernel/early_proc.c.obj
llvm-size build/obj/src/kernel/early_proc.c.obj
llvm-objdump -s -j .text build/obj/src/kernel/early_proc.c.obj
```

- 基线 GCC 首次运行：IPC 关闭通过，开启后 `partial=0` 在第二轮触发 `unexpected panic: early IPC extra exit summaries`，台架退出 134。按两种 IPC 设置逐项隔离重放 12 种输入，共 24 对，基线 11 次同一误报，修复后均回收；另 13 对（IPC 关闭或发送身份不足）结果保持不变。关键行 `PAIRED_PASS corrected=11 unchanged=13`。
- 候选 GCC 正常通过。Clang 首次因固定 LLVM 目录不含 ASan 运行库而链接失败，未执行；改为无插桩 Clang，重新跑 GCC 插桩和 Clang 独立对照。两次分别 60 个进程、216259 项断言、110 次退出回调与 110 次合成回收、28 份实际 FIFO 通知，末行 `HOST_LIFECYCLE_COMPACT_PASS`，不重复累计。覆盖多次资源耗尽、上一样本已收取/待收取/仍准备、终态及启动拒绝、旧 ID、跨监督者拒绝和回收重试；每次检查全部 IPC 身份与端点容量可重新申请。
- 首次目标对象已成功编译，额外抽取 COFF 裸代码段时 `llvm-objcopy` 因单独剥离节后缺少重定位目标失败。保留完整对象，以 `llvm-objdump` 只读复核，四组编译通过；关闭 IPC 的 .text 转储一致（1043 B），开启时 .text 2469 → 2533 B、BSS 48 B 不变。未做整机链接、容量与双固件验证。未新增公开 ABI、真实进程父子关系、普通 IPC、抢占、阻塞等待或用户态权限，未勾选里程碑。

## SHA-256

全量日志只留摘要；宿主夹具和补丁摘要另列，主仓不含夹具。

```text
e9d004fabdf5a0ac8de583b37c73791fe94f37b3c80f322c67c1c30419421805  logs/baseline-gcc.log
98b70879d6e7b48e364b481fadee4df8242f75ca2cf5774462335797dbf02c8a  logs/host-paired.log
d6aaf4e866e1b4dcf95368ee446247d0c3ddd66e6798cfbfb9ba289e61786ef0  logs/next-clang-final.log
8a2fc6dead6100b75c71a41092ecefab7c0e3d490eb35361a4cc78412d3b1f8c  logs/next-clang.log
e05e96c4032071828d8a45cf575c407ae44d6574a69cdf657c639913f9cfd218  logs/next-gcc-final.log
d595fd26504202353942fa04b04e3d86961eced5d56707ad5faa45af55e38d93  logs/next-gcc.log
58e01a3d3c73e53c203f1b36d74937c734472d04b693b1d05f50f5514222137e  logs/objects-retry.log
290c167cd1f019a8d6890d45a080f86fc13abcea623529d8c1364082f5a1f214  logs/objects.log
8d40502a8673fc364fbf2b770cb746d5bfb259b33dce626a87ded7e7ebf05cf8  host/check-compact.sh
cca88acdd55ea7775b7f130175a4d23f16d3d09c5fd666768484bf37956bca44  host/early-wait.c
b329d0fd96bae5cc30be60aa1a39db15ff07c33736fc8f4e933047fa2e077f66  host/no-watch.c
724bd224bbf9185c01e3ffc0fd8c1de7f59b143fceb77b77d2e91107aca4cc99  observer-id.patch
```

## 已推整合树复验

主仓 `1a539838c3fcde16e4cd054a442de531a982df00`，树 `a73ce9cdcb27f7145592a8ee083791d5036326c0`。在相同固定工具和权限配置下分别以 GCC 与 Clang 运行原夹具，均为 60 组、216,259 项断言（两档各 30，结果不累加）；末行 `HOST_LIFECYCLE_COMPACT_PASS`。在独立干净检出 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [开关] all check iso usb`：默认、`EARLY_RUN=1 IPC_ENDPOINTS=1`、`EARLY_RUN=1 IPC_ENDPOINTS=0` 均通过；Live PE 依次 1,019,392 / 1,027,072 / 1,014,784 B，未改变容量上限。

仅宿主重放相同内核启动者与账本，没启动客机、没有截图；未新增再次启动、普通进程对象、实际抢占或普通用户 IPC。全量日志保留 SHA-256：

```text
dbee955b3ddf193336e8a1806dd6a6d0a3b4d891b978a2ffde0ea94d7407bbfd  gcc.log
40c8ecac8c5ecc9aab73a02742b851fe1697eb015af225baa671bce1f262744d  clang.log
d3a4abbda28de9864cb671c90cddabf51bb4a8d053585d308373edb8e5cf96eb  on.log
c25556bf2741053593679af41a2eb9d1271bd8ca2e1b52c9ed35256fdadb630b  off.log
fa4a13f4476efcc63a764b0a458e193895e8782d181d5c7a40d2932f65044ac0  default.log
```
