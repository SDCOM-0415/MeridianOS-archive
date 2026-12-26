# 原生映射：内核主任务独占绑定、调度交接与脱栈回收

2026-12-26，主仓提交 `aa4cb80f59135ec95d2bb4f0eeb16972c3b3bae2`。基线 `08abb93f3be679756e6a1d7c2104b75ad7ff7764`，候选树 `5a3c36efae584875b4a2ee32c6c819563bc9c342`。Linux x86-64 容器；Rust 1.85.1、GCC 14.2、Clang/LLD 19.1.7。预取工具快照 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，由主仓 Makefile 校验。

**本记录只涵盖宿主和构建。** 没有运行固件、来宾、用户指令或特权态切换，无磁盘设备、加速器或截图。双固件启动回归另记。绑定的是一份非活动映射，不是已安装的用户页表。未验证普通进程抢占恢复、硬件调用、故障隔离、用户 IPC 或根卷服务，不计 3A 勾选。

## 构建

在独立干净检出分别执行 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [配置] all check iso usb` 及同配置的 `installed-root-tool installed-root-base`。普通 PE、Legacy BIOS、受控测试盘、5 个宿主程序、Python 23 项、ISO 与 USB 均通过，日志为 `Ran 23 tests ... OK`、`BUILD_PASS`。部署工具和模板另外构建，`llvm-readobj --sections` 验证唯一的 `.mrdroot` 只在模板中，普通及 Live PE 均为零个。未封装或启动模板，也未访问根卷。

| 配置 | 普通 PE | Live PE | 距 BIOS 上限 | ISO | 部署模板 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 默认 | 476672 | 1019392 | 12288 | 20260864 | 484352 |
| `PROCESS_TASKS=1 NATIVE_CONTEXT=1` | 480256 | 1026048 | 5632 | 20273152 | 487424 |
| 上行加 `SERVICE_TASKS=1` | 482816 | 1031168 | 512 | 20285440 | 490496 |

单位均为 B，Live 上限 1031680 B，各档 USB 67108864 B。仅原生配置使用的 IPC 也选用已有的紧凑优化，不删除模块或提高容量限制。组合档仅余 512 B。

## 宿主复验

从候选检出根目录执行 `bash "$FIXTURE/run.sh" "$NEW_OUTPUT"`，另取独立检出执行 `bash "$FIXTURE/config.sh" "$OTHER_OUTPUT"`。FIXTURE 为本记录的 host 子目录，输出目录此前不存在。

- GCC -O2 + UBSan / Clang -O2 × `SCHED_TTY_BUDGET=0/1` × `SERVICE_TASKS=0/1` 共八组，全部 `NATIVE_LEASE_PASS`。仅 GCC 编译的 C 代码带 UBSan。真实项目调度器、内存分配器、ELF 校验、页表管理器、进程账本、IPC 身份及编解码器；宿主只用对齐内存、ucontext、计数时钟与可用性信号代替硬件。两段静态 ELF 仅作数据。夹具读取内部绑定及暂存参数以观察状态，产品不向回调公开这些身份。
- 每组在 `contexts.inc` 的 `frozen`、`inspect`、`check_native` 和 `parent_lease` 中核对旧暂存身份失效、绑定态拒绝诊断和通用写入/销毁、持有者只读、非持有者和非回收方拒绝、等待后恢复、操作重试、同槽换代。19 次准备失败无任务发布，含 17 个分块写入位置、无启动块和栈分配失败。首次复核暂不可用时不调用可信函数。绑定父任务可等待子任务、在回收暂不可用时重试，并只收取一次。
- `lifecycle.c` 核查每次涉及绑定任务的栈切换都有内核根检查，实际释放发生在控制台栈且旧任务已从表中移除。回收前根证明暂不可得时保留整个队列项、栈和身份；脱栈后映射复核失败时保留代次及帧。没有触发不可恢复的内核根丢失停机。抢占均为受信内核回调，内核根是宿主 HAL 的契约输入，不是硬件切换。
- `config.sh` 以同一输出目录轮换 `NATIVE_CONTEXT=0→1→0→1`，四个对象均按配置重建，六个绑定符号数量依次 0、6、0、6；不依赖 ANON_VIEWS，另检验服务桥与 TTY 预算同开对象。四种无效依赖或参数按预期拒绝。12 个改动行内的 Markdown 链接和锚点通过。README、路线图、决策、bringup、早期样本入口及分页 HAL 未变；没有改变公开调用编号或既定里程碑。

每组关键行（后两行分别为服务桥关、开）：

```text
PASS leased_parent_retry=1 child_detached=1 reused_owner_new_generation=1
PASS frozen_owner=524 frozen_other=275 queued=264 exited=4 root_checks=661 off_stack=264 deferred_stack=1 unavailable_entry=1 detached_retry=1
PASS staged=264 private_exit=258 continuation_return=1 preempted_callbacks=257 blocked_parent=1 retry_exit=1
PASS tasks=3349 collected=3349 allocated=37202 freed=37202 principals=3403 retired=3403 switches=6964 free=256/256 rejected=155
PASS tasks=3883 collected=3883 allocated=43076 freed=43076 principals=3938 retired=3938 switches=25101 free=256/256 rejected=155
```

## 迭代记录

- 首轮目标对象、原生构建和八组宿主通过，原生 Live 1031168 B。第二轮将绑定所有者与暂存身份分开并紧凑编译 IPC，Live 1025024 B。随后补入独立回收身份、切栈核验、父子重试与旧代次回归。以 `60094a361ad35befdc901d8b92010edbc0cbffa1` 为基线的树 `998759937fee55ccb537753762b4d87126529f1c` 的八组宿主及默认、只启私有任务、另加服务桥、另加原生、两者同开五档构建均通过。重基后三档 ISO、USB 分别与重基前同配置同哈希；未在新基线重跑另两档全构建。
- **一次附加核对失败。** 重基前按所有对象整文件 SHA-256 比较重复编译，`scheduler.c.obj` 不同，`cmp` 报 `differ: char 208, line 3`（哈希列表）。另取全新检出逐字节复核，两个开关状态都只有 COFF 文件头偏移 4 不同，`llvm-readobj` 显示该字段是编译时间戳。复验只容许 C 对象的该时间戳字段变化，Rust 对象仍全量比对；没有改写对象或放宽交付镜像比对。两轮核对通过，未声称 C 中间对象原始哈希一致。
- **硬件接入缺口。** 现有架构层只提供受保护内核根核验和早期单次样本专用门。普通执行仍缺受授权的启动对象、独立硬件入口、每任务完整陷入与恢复现场、活动用户根的安装及返回内核根后解除活动借用。不能用本次排他绑定或诊断快照代替。

## 指纹

仅保留关键结论、样例行与 SHA-256；完整构建日志、原始对象和镜像不入仓。default 为默认，native 为原生主配置，combined 为原生与服务桥同开。

| 镜像或模板 | SHA-256 |
| --- | --- |
| default ISO | `84bcc6ec219a9d18ba1687212b85d3c364c154e59da10490550dfd30d575d7cb` |
| default USB | `a9fb9b0c42bd937eb2b760f446b9f9f7e4d333b41d57b25cd479e73de42e46a3` |
| default 部署模板 | `883064c3e82db24d58aebda15bd877bd83c28b2accef218e584e1d28a59d4fd5` |
| native ISO | `e3e147d18c7fc4f23e80dc928d73feb4a1f3faad1365331ac77df396d12b8e67` |
| native USB | `8bb7b8991b14d9ad5b0824d0b66df978f9358e32aaccc5a260b202b23f142c0b` |
| native 部署模板 | `a494cb5295cdca52a23a56cab3f8b9773f0caf247f6f9f893c13f7aba84e388c` |
| combined ISO | `43aab4bc2b208778f58095fce2be0816800362516c7251bda04cd1f1e9312b30` |
| combined USB | `c8a987fa850f9160fe5dc397c62c71ea3d3da190ed0e0a0250882fb9be447753` |
| combined 部署模板 | `6119b9131032fa4c312e2b8d7906594fa26e22a3cf6304cdb857255f5f328f0a` |

| 全量日志与结论 | SHA-256 |
| --- | --- |
| 最终原生构建，通过 | `e9dd503f6df39f392ae71eecb59ba6923ffe9128ffc3a9279da229236effb37a` |
| 最终默认构建，通过 | `9eb1e6d35684880ef7d31d069e9e31af116cb04d57ef72d1fd6066b0c5fd6206` |
| 最终组合构建，通过 | `aa4dfc28937d0a74966c0a6ed1839160ef400d07c9a4e44955abbc7779e31ab1` |
| 最终原生部署构建，通过 | `6a5ae8660ad6b684bbe0f8ff63314b2b2d399b7faa62c1ab00a1179b4e8b03e0` |
| 最终默认部署构建，通过 | `b57151f67ab3eaadc92ad919520146bdc0231c9a9c5733815907f5a726bec754` |
| 最终组合部署构建，通过 | `786c70c1b8267d12651ab00cabecee76908884f447095d107e91a2abe029a297` |
| 最终八组宿主，通过 | `1bce9ac814389a323165f48d576daa2220f4a7a00dd7618c2e0b8fc2a22e5294` |
| 对象时间戳定位与配置，通过 | `04d2966fbbc268fcd104111e833ac80cf6fb40a823ea3d0e1a33527be9151f69` |
| 归档配置脚本复跑，通过 | `d924c891466e8b51d27c7d278bf6e80b3f809b4a0a3a60576fd5f29333228ff6` |
| 重基前对象哈希比较，失败 | `c50c1b2ce8f1bfd93099f876077314199db69b2beffc8754e08f14d5de329a63` |
| 重基前八组宿主，通过 | `d671185b2f0376c27b12eff1ff46bf04ed1e5edcb6bd5d716228c7425a5826fb` |
| 重基前默认，通过 | `08cefba188737ed0131b32159406d9854836290d43adaaaff7a2b6cc631f00cb` |
| 重基前私有任务，通过 | `47a821c722d0c7dc1d5001cebb63ad8bd4861dcbf809f0f32c5df1e082e6d4bb` |
| 重基前私有服务，通过 | `35e2d243e868b9cb88cf21db43b820c283353dbc4d036c8b97c05c82cb00ffcf` |
| 重基前原生，通过 | `82dcfddee1b09d6ed20f5f6b5db51cc4a535aff60e364cdb2fb365c755d7ecd0` |
| 重基前组合，通过 | `49e41dd9dd8f47be7c561610da96de7806b7bd5fd067f678193b746e6037709a` |
| 首轮目标对象，通过 | `8f93dc78a6dda5787a702b00ccf9fc5dfd2dc3566aed6774ab9f44ec9d90f339` |
| 初版原生，通过 | `6b7b22f0583d6cb40aeea5e633dcebf900e7cfaea58f9daf292259bfe1c76d4d` |
| 所有者分离版原生，通过 | `01e72685f9f8bd1003b37f0fc44f5fea1e1ed8234ccaa5ef495322bb59ebc687` |
| 初版宿主，通过 | `92c72f8a8de4d8f2d80484af3a5259db866276d45abe07f8462dcf2b3ea296c8` |
| 所有者分离版宿主，通过 | `44a2537c38c9b65a665a7d798e1f25a717ce4c5032919d09f1a198d94cde4315` |
| 增补父子重试，通过 | `43e0b9fdd4a5229375473bca89aae0a9a71ecb6b2407781604fb9507769265ef` |

## 整合双固件回归

精确树 5a3c36efae584875b4a2ee32c6c819563bc9c342。2026-12-26 UTC，独占 QEMU q35 TCG 单核 256 MiB、无网卡、无硬盘、只读 Live ISO，OVMF 用一次性变量副本。PROCESS_TASKS=1 NATIVE_CONTEXT=1，EARLY_RUN=0。
SeaBIOS、OVMF 均通过冷启动、version、维护 TTY、ps、sched、ps、终端切换和关机。只验证既有启动与调度；没有启用活动映射，不运行用户指令。
一次预检误指向不存在的 boot.log，FileNotFoundError 后终止预检，未启动来宾；使用重基构建的 rebase-native.log 复核通过。
全量编排日志 SHA256：2f4ae46fba624dcf095cebc9b2489d6ac7119c10869a30399a66be4218e559a8

### bios

2026-12-26T12:31:25.841417+00:00 → 2026-12-26T12:31:30.797601+00:00，退出码 0。ISO SHA256 e3e147d18c7fc4f23e80dc928d73feb4a1f3faad1365331ac77df396d12b8e67，真实 PNG SHA256 c86160291c4e122cf4346fcb126472f4d813e074beca82db61c3f6c235ea0aa7（不公开文件）。
块统计：{'rd_bytes': 1052672, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0} → {'rd_bytes': 1052672, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}。
- serial.log SHA256: e9a1171f1d058c9a5fdc98a305c08676433fa8cbcb61e5b11deca6014fd844ba
- kernel.log SHA256: 7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81
- qmp.log SHA256: b550adc3cfcc92345c3f15079728f7dfc7df409e2da8cac691ddd155a204ba28
- stderr.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

```text
TTY: virtual consoles ready count=2
Power: ACPI S5 PM1a=0x0000000000000604 PM1b=0x0000000000000000
EARLY: ELF mapped and released; not run
SCHED cooperative reclaimed=0
SCHED trace=ABABAB reclaimed=2 idle=1 ticks=2
SCHED demo PASS
SCHED cooperative reclaimed=2
Shutting down...
```

### uefi

2026-12-26T12:31:30.804258+00:00 → 2026-12-26T12:31:41.374261+00:00，退出码 0。ISO SHA256 e3e147d18c7fc4f23e80dc928d73feb4a1f3faad1365331ac77df396d12b8e67，真实 PNG SHA256 6d7a30897ee933ec41b71ce8f5ea25c2b440a1a9fdaa958c5c6ee20958f841a5（不公开文件）。
块统计：{'rd_bytes': 1181696, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0} → {'rd_bytes': 1181696, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}。
- serial.log SHA256: 39215e3b7da3b01939244e371f39855c99d716b4036777cdc03c343a11cb7705
- kernel.log SHA256: f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb
- qmp.log SHA256: 40a192250987ef6682ace27cf83b2c032d84492ef4917dcecbb1018b80e6e14f
- stderr.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

```text
TTY: virtual consoles ready count=2
Power: UEFI ResetSystem shutdown
EARLY: ELF mapped and released; not run
SCHED cooperative reclaimed=0
SCHED trace=ABABAB reclaimed=2 idle=1 ticks=2
SCHED demo PASS
SCHED cooperative reclaimed=2
Shutting down...
```
