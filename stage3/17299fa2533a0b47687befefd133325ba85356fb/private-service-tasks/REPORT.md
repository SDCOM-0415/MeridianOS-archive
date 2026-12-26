# S3-INIT 前置：私有服务任务（宿主生命周期与双固件启动回归）

2026-12-26 UTC。主仓基线 `1454526d32b4308884cc39a04b6532bb8265d39d`，候选 Git tree `cec56d967d513dfc8ae0e9dbf9b6b7e38a9587ab`。验收针对该源码树，最终主仓提交 SHA 以存档目录及整合记录为准。构建工具固定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，预校验缓存。Linux x86-64 容器，Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2.0、NASM 2.16.03。宿主执行使用内存夹具，不启动来宾、无硬件加速、无真实块设备。仅构建镜像，不将镜像、原始日志或缓存入仓。

## 构建

各档独立干净检出，`nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 <配置> all check iso usb`。每档通过原有 surface、boot-map、tty、console、shell 与 23 项 Python 检查。安装/Live 两份链接表只在开启档出现 10 个桥接符号。Live 上限 1,031,680 B，未上调。

|配置|安装 PE / Live PE 字节|Live 余量|ISO / USB 字节|结论|
|---|---:|---:|---:|---|
|`默认`|476672 / 1019392|12288|20260864 / 67108864|PASS|
|`PROCESS_TASKS=1`|479744 / 1025024|6656|20273152 / 67108864|PASS|
|`PROCESS_TASKS=1 SERVICE_TASKS=1`|479744 / 1025024|6656|20273152 / 67108864|PASS|
|`RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1`|482816 / 1031168|512|20285440 / 67108864|PASS|


- `make -n <配置> all`：五项拒绝符合预期。SERVICE_TASKS=2；仅 SERVICE_TASKS=1 缺 PROCESS_TASKS；两开时另关 SERVICE_PLAN、EARLY_ELF、IPC_ENDPOINTS，分别报对应依赖错误。
- 保持 PROCESS_TASKS=1，依次令 SERVICE_TASKS=1→0→1，以相同参数增量编译 `build/obj/src/kernel/{process.rs,service_plan.rs,scheduler.c,ipc.rs}.obj`。共 12 次对照同档干净构建，排除 COFF TimeDateStamp 后逐字节相同。Clang x86_64-pc-win32-coff -fsyntax-only 验证 C 事件 32 B、快照 96 B（held/next 分别偏移 80/92）、提案 688 B、回执 24 B。
- `git diff --cached --check` 通过；未改变路线图勾选。

## 宿主实测

在主仓检出目录运行 `bash <夹具目录>/run.sh <尚不存在的绝对临时目录>`（MIN_IPC=0 默认，另测 MIN_IPC=1）。使用真实 service_plan/service_order、process、scheduler、sched_policy、memory、slab、sync、IPC、kvmem、ELF 校验和非活动页表等入口；HAL 以静态 RAM、ucontext 和模拟 tick 代替硬件。默认 IPC 发现与事件启用。GCC C 侧 UBSan 和 Clang 各跑 TTY 预算关闭/开启，共 4/4。未执行映射的 ELF 指令。

每档主要输出：

```text
PASS admissions frame_rollback=11 stack_rollback=4 thread_cap=126 outsider=130
PASS detach FIFO=4 nonreturn=1 retry=4 no_slot_reuse=1
PASS held_expiry=1 bound_before_dispatch=1 adopted_before_resume=1
PASS parent_retry=1 inaccessible_before_cleanup=1
PASS family rounds=1024 waits=3083 cancel=128 timeout=256 orphan=256 preempt=128
PASS return-before-retirement=1 inflight-loss=1 planner-disjoint=1
PASS services runs=142 full_reverse=128 managed=529 confirmed=523 requests=520 waits=529 blocked=129
PASS tasks=3617 collected=3617 allocated=39941 freed=39941 principals=3653 retired=3653 switches=24435 free=256/256 rejected=155
SERVICE_TASKS_PASS
```

- `services.inc:124–208`：创建仅占有实例，等待自报且仍存活才确认。连续多轮调度和轮询中故意延迟返回，持有原票据，不越过依赖。返回或直接离开后仍须脱栈并释放映射；普通 wait、旧代次和错误 PID 重试均不能抢收。
- `services.inc:209–304`：循环、缺必需项、可选缺项、空/超量、损坏镜像、容量耗尽、退出零、直接退出、报告就绪后即时退出、取消竞态、孤儿接管、已确认依赖意外退出。先退出者即使先完成底层回收，也按计划逆序交付结果。
- `services.inc:305–402`：在回调已写入结果、调度器尚未标记 EXITED 时注入两次计时中断触发切换；不能误认就绪。前序实例退场且下一步正在就绪时不能误报健康。公开顺序会话独立，128 轮四层倒序逐一交付。另有 `lifecycle.c` 原父子等待、超时、取消、孤儿、资源回收与抢占回归。
- 每档受管任务 529 个、一次性交付 529 份；523 次确认中含 3 个确认后自行退场的实例，520 个在受信工作函数内实际观察到协作停止请求。另 6 个确认前退出。不把请求视作退出；阻塞清理 129 次，均显式核对当前阻塞 PID 后才重试成功。

## 失败与迭代

- 开发构建 tree `b01dc26a442095840fbd87cd955df43e83ccc7c5` 两开 PASS（Live 1,024,512 B），后续加严守卫退场和阻塞重试检查。早期 rustc `--crate-type=lib --emit=obj -D warnings --cfg os_service_tasks -C opt-level=s` 单元编译通过，无输出。
- 宿主第 1 轮 tree `c9651090400541227b9be1e6ff7cb151ff900994` **夹具编译失败**：`services.inc:33: wrong_context redeclared as different kind of symbol`，与原计数变量同名。只重命名夹具函数，原树第 2 轮四档通过（每档 139 个计划、525 实例）。第 3 轮 tree `ec90639d3003bd1beaef248a62900e9d87002a98` 加强阻塞 PID 与错误重试后四档通过。第 4 轮最终树精简 IPC 加不同时序检查四档通过；第 5 轮干净最终树使用默认 IPC 事件和发现，四档通过。第 1–4 轮记录的 Git HEAD 为基线，实际对应树按提交前暂存内容另行记录。

## 校验摘要

以下为各全量原始日志的 SHA-256，结论如上；夹具仅列源码校验值。

```text
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  compile.log
2ff115a7d8141ce6cb48d0ad5e81d71639076a1268b2ee4d32124024faae4aa0  test-1.log
926396b5f238a62aa954225103e2b48b21fd6a2f5b00f2569821e4779c38626b  unit-1.log
59c1263a5d0288b4483d0125979adec47737691d482f687aaf473b6edba873db  unit-2.log
fb904e785295e3eab2f61df5f6a7652705f71204238e0376306f0c51a8a291b0  unit-3.log
70180637cf4ddb7a5a83a66132f0ccf8fd7e5b921e42e065ce52610aefe700c2  unit-4.log
ad8698b09a3afd28dc3909e90063bd0c53afc116cb81708ca4a975f3fca2fca3  unit-5.log
a9b6a1b8bf40f29e71baebe98107beb0aff092d10b03b94ffa9c9e9ef0228d8e  normal.log
c873abe54844f4b311ce472221be955efd85f8d8ac2de4a9d4906276087e22c3  ledger.log
586096705eb0b9046efcaa78a541d0070bbdcd9bb44da4f26546bdbffd71d7e1  active.log
37a1b8038081de29e6bb5ee82bca9fd280311b951345ca6be2ad8fe0971185b0  tight.log
ced165edb945143bea32118a7d47ba3157afcff9043470c5439430996aefa964  negative.log
832d5c9a9989c60c291856f8824e47cb9d1580306df0dfcf7db908cadf27ed2e  toggle.log
ce4a591433bc2c90e5309bd022130ad4b63dc1e188b00c913825ddb263d5add8  run.sh
57208d8d1a255c07ee2d2509e7e89048acc0dcbda23de374dc0a23f8eaf99984  lifecycle.c
2d456bf742fdf2eb7a4be01472f8e4db9a6b9430c483b37f9459f17cf9932035  services.inc
```

## 未覆盖

无自动启动或产品调用方，无普通用户态服务、PID 1、根卷切换、凭据/权限、进程间用户 IPC、强制停止、自动超时或重启。控制台需显式推进；不合作的工作函数会保留步骤。历史健康仅为最近一次全部确认记录，不代表持续在线。宿主测试不证明真实页表执行、硬件中断、固件或实际登录；双固件启动回归另列，不能据此勾选 S3-INIT。

## 整合提交与双固件启动回归

发布提交 `17299fa2533a0b47687befefd133325ba85356fb`，树与宿主验证精确一致。QEMU 仅用 SERVICE_TASKS=1、PROCESS_TASKS=1、EARLY_RUN=0 对应的只读 Live ISO，SeaBIOS 和 OVMF q35 TCG、单核 256 MiB，网卡关闭、无硬盘，OVMF 使用一次性变量副本。独占窗口逐台执行。
串口逐条测试 version、ps、sched、ps、Alt+F2、echo VT2、Alt+F1、shutdown；只读 ISO 全程零写和 flush。此回归没有调用新桥接来启动服务，健康确认和实际倒序退出的证据仅来自宿主专项。
QEMU 编排全量日志 SHA256：`4c239540e72d7baf4f71c12ebc920631bef2552eda018a4ddffea470c483e8fd`。

### bios

窗口 2026-12-26T02:30:29.387860+00:00 → 2026-12-26T02:30:31.266390+00:00，返回码 0。ISO SHA256 `4e1e63d7bcf1ce01d2ddedbcaf7d2bf67937dad79648563ea603152207861a00`，实际 PNG SHA256 `23a7b280fe2a0632b90c411c9ba185380034d97c919ce66e1d1a0a4f244bd5dc`（不公开文件）。
块统计：`{'rd_bytes': 1052672, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}` → `{'rd_bytes': 1052672, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}`。

- `serial.log` SHA256：`8a1c63391efa6e56d3e9e3f84c96fd359a212f66ec94735557001e3c544cbe52`
- `kernel.log` SHA256：`7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81`
- `qmp.log` SHA256：`d2038a5a7c7ba5b65a14b2b180ad3a6ffb16ad1ac09d41b0f6fcc460f34235c0`
- `stderr.log` SHA256：`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`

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

窗口 2026-12-26T02:30:31.267746+00:00 → 2026-12-26T02:30:36.126290+00:00，返回码 0。ISO SHA256 `4e1e63d7bcf1ce01d2ddedbcaf7d2bf67937dad79648563ea603152207861a00`，实际 PNG SHA256 `af54092898653ce0b687621328282b20ddd483b233b118c93dab2c238ee9d13c`（不公开文件）。
块统计：`{'rd_bytes': 1181696, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}` → `{'rd_bytes': 1181696, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}`。

- `serial.log` SHA256：`913be0428a1c5b00bb2f9884587c5161fe092e44d5111526401745d502a0e483`
- `kernel.log` SHA256：`f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb`
- `qmp.log` SHA256：`1091b0f4f45e55c93250605bb756a1edde51da8907dcb9ad9b64e47ec9eb93ed`
- `stderr.log` SHA256：`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`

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
