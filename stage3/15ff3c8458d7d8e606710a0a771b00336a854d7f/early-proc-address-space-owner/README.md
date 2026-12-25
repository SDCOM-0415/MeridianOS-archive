# 3A-2：早期监督记录与非活动空间的所有者

2026-12-25 UTC。主仓 `15ff3c8458d7d8e606710a0a771b00336a854d7f`。独立验证基线 `95e2c7e3a42e37237f3b086d55a433382d046d90`（tree `011c3922b9d191d805cf834a3cfa1d668cb8f6a2`）。只应用这份补丁得到 tree `57636a1dcd858d7603840e0516bccd66e3cd567b`，若基线或整合树不同，最终验证另列。

原有受信启动者记录现在也用作同一非活动映射的稳定所有者。记录中保留调度器确认的监督线程 ID 和映射代次，不另存可替换的所有者指针。先预留，建图和观察端接纳流程结束后才发布；创建失败可在同一槽重试，不消耗 ID。回收期间同一记录暂不可取；若底层销毁拒绝，保留退出结果和映射以供重试。没有新增公共入口，旧上下文与身份校验、样本数量和早期硬件路径均不改。

## 宿主与命令

Linux x86-64 容器，Rust 1.85.1、GCC 14.2.0、Clang/LLVM 19.1.7，单任务，C 区域，UTC。下面 H 为独立本地合成夹具，D 为新目录；编译标志及日志摘要如下，夹具不属于主仓。

```sh
# 两个源码根目录分别用 base、fixed，新输出目录各不相同。
nice -n19 bash "$H/object.sh" "$D/$stage-gcc" gcc "$stage"
nice -n19 bash "$H/object.sh" "$D/$stage-clang" clang "$stage"
# 候选树再跑早期退出观察兼容回归。
nice -n19 bash "$H/check-compact.sh" "$(mktemp -d)" "$H"
nice -n19 make --no-print-directory -j1 VERSION=dev EARLY_RUN=1 IPC_ENDPOINTS=1 build/obj/src/kernel/early_proc.rs.obj
llvm-size build/obj/src/kernel/early_proc.rs.obj
llvm-nm -g --defined-only build/obj/src/kernel/early_proc.rs.obj
```

`object.sh` 实链 `scheduler.c`、`sched_policy.rs`、`sync.rs`、`early_proc.rs`。宿主 HAL 用 ucontext 交接栈；身份、调度、线程创建、退出和 join 用项目源。合成空间服务只记录所有者及代次；禁止用户复制而产生已支持的跳过状态，硬件运行入口一旦被触及立即终止，本组未触及。独立插入回调检查创建和回收的可见性，刻意比目前静态提供者更严格，不代表当前普通启动会发生嵌套调用。GCC 的 C 侧开 UBSan，Clang 为独立常规构建；Rust 为 no_std、opt-level=2、panic=abort，未插桩。

## 结果

- 各编译器分别测先收取 1 和先收取 2 两个顺序。每组 28 个真实内核工作线程（协作、带权两类）和 56 次宿主栈切换，均不能取得控制台记录。前置空上下文、带外层保护、过期 ID、创建失败与回收拒绝均符合预期。每组 1,026 次创建尝试及 1,026 次回收尝试，最后准确归还两份合成映射。未投递硬件 tick，不代表用户线程抢占。
- 基线允许嵌套尝试再次进入读取器或销毁提供者；夹具在第二层立即拒绝，没有触及任何硬件或真实内存映射。候选两个入口的嵌套提供者计数均为零，另加接纳时仍不可见的检查。每个顺序关键段如下，重复验证不累加：

```text
base  checks=42173 image-reentry=2056 nested-prepare=2056 nested-destroy=1026 nested-wait=1026
fixed checks=43211 image-reentry=0    nested-prepare=2058 nested-destroy=0    nested-wait=1026
SCHEDULER_OBJECT_PASS
```

- 兼容回归使用 C 启动者、真实 Rust 账本和可选 Rust IPC，硬件入口只返回合成状态，不执行用户程序。GCC C 侧 ASan/UBSan，泄漏检测关闭。IPC 开关共 36 组，211,245 项断言，62 次回调/回收，8 条观察摘要，均通过。另以改用实际 ID 的独立 C 观察对象（Git blob `b194b433fc644783b3a971718897cda214545a01`）作关联对照：将该批 60 组夹具的编译输入指向该 C 源，其余使用本候选，GCC 和 Clang 各 216,259 项断言、110 次回调/回收、28 条摘要，均通过。此项属于跨批配对测试，不把另一批 C 源算入本补丁。
- Makefile 生成的 UEFI 目标对象与独立 Rust 编译逐字一致；原树和候选分别为 text 1,546→1,673、data 120→69、BSS 120→104 B。五个导出符号不变。Markdown 围栏与相对链接、C 接口和路线图未变检查通过。

**未验证**：仅开发配置的监督者和非活动空间生命周期，不是可调度的普通用户进程、活动页表切换、父子关系、通用授权或阻塞等待。无整机链接或容量结论、无客机或截图、无磁盘或真实用户态执行，不勾选里程碑。

## 摘要

全量日志按规则仅存 SHA-256：

```text
0ed7b7a29d80df5f11ee3b30aac3602d492a64c156f321133e5ef84aa831c5bc  base-clang-01.log
220f9b190ad216107ae83faaec829e57508aa95333e9d540a9dac9e3f0bbb2b7  base-gcc-01.log
789e9634ab88731466962c8c707b9f588ba6385fdb3e588902d395ffb7222df4  fixed-clang-01.log
73d945d7403b5e11dcfa0c535f8e95d2b05127080af11f99b46d2c334ad71dd0  fixed-gcc-01.log
cc9f0736fd961cd9f6ae53a471206a09f18bc558153dc895d8ddd843ce6f4bb5  joint-clang.log
ab1cd78e85b5bb5a4a0c077af8ae3310d80bbf277ee6c7d1c2344ebe26496b5a  joint-gcc.log
6bc279f9a4c919a81c4a5c33109c0de788bb7176b90d2c6315c69173f8ae9a9a  paired-inputs.log
af7b40c2ad60c9e7c02be88d2a7b896dca178e014f0f985437c5cf0849904182  product-object.log
c859e64995cf6725ac7bc04992ce7bee163691892154f5108ed8772ce3bf02a4  regress-01.log
d49e768325aa31b74d65691901cace966f794bd23bc69904ce931a81c67d4d02  review.log
a9fe68796222c6be3e357ee79f8536c9e1d0af32c92f98687aa8f5c36fb13b72  host/hal.c
5cace074ac28d3c9db5e79b67aa14291d6968069c2ba49969bd52c631d5d54af  host/lifetime.c
062d8b150fce14dc4d7fb21a6bc9fa3131b9ca17db69a3a2a068fbec4ba07270  host/object.sh
820e39c37c848ed80c959a03f07f2b99a0fe5b4dd60253a7745aa8ca3df27ba7  proc-object.patch
```

## 与独立调度器回滚候选的配对复核

2026-12-25 UTC。按上节相同宿主命令另做配对：只将 object.sh 编译调度器时的输入替换为独立候选 scheduler.c（Git blob `6ce2a96b31b4f266acb4858ad82e1928babe28f7`）。GCC、Clang 每种两种顺序，结果与上节候选相同：每个顺序 43,211 项断言、28 个拒绝、56 次宿主栈切换，未发生重复销毁回调。这里仅证明两份源码之间的普通调度与账本行为兼容，不把它当作独立调度器回滚测试或正式整合树的替代。

```text
41558351e0f9c90587b38ec96ee61538745fd0f96d6d498bec1ad0e6e9ea0691  sched-pair-input.log
e6f7ae23f4afe6917959b72f2c708847893989d4b22259b5ab442f7f618f9517  pair-sch-gcc.log
50b1a404005520634a307d02c466a43611ef9a577bec492095a557e60e5e7c30  pair-sch-clang.log
```

## 已推整合树复验

主仓 `15ff3c8458d7d8e606710a0a771b00336a854d7f`、树 `7e81ee348aace7911f80d0996addb7fe182fd391`、父提交 `21970637257cf96772d92217b8100ca12a9bb355`。实际 scheduler 新旧维护配对之后，以 GCC、Clang 两编译器和每种两种收取顺序复测，各组真实内核调度器宿主切换及 43,211 项断言通过；联用 C 观察修复的 60 组独立宿主验证也通过。没有触及实际 CPL3 入口或页表。

用固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，三组独立干净检出 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [选项] all check iso usb`，默认、`EARLY_RUN=1 IPC_ENDPOINTS=1`、`EARLY_RUN=1 IPC_ENDPOINTS=0`，均通过。Live PE 的实际尺寸见下。未运行客机或用户程序，这不验证普通进程、隔离、父子等待或用户态 IPC。

```text
default.log:build/live/BOOTX64.EFI 1018880
on.log:build/live/BOOTX64.EFI 1027584
off.log:build/live/BOOTX64.EFI 1014784
1e2c7bb26472ab74673170285db2651ac85e6053260df160e657dd4ff209a357  default.log
f488792c229af6e252237351ab8b142257e93d90245ea85a1be0cd034aaed956  on.log
16bc97a90b2616032bf45a926be51295e07d15cc6cd886965e982a92fd17f27d  off.log
a539bf5ad31365e4cf6543cd227c024e6c20709e0a69734eeb8d66d028e8c7b6  gcc.log
d2a3e86de10a2fd64d8333b8596f3f3377a2d2609cfed4c1a0f210fa5ddbcdd7  clang.log
f86a1ebe36d85bf820472a2e2917c7afcef3e6a6f9d28d6ae7091fe1f71e8718  observer.log
```
