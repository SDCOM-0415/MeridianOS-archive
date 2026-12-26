# 3A-2 私有进程任务：创建回滚、脱栈回收、父子等待

2026-12-26 UTC。主仓 `1454526d32b4308884cc39a04b6532bb8265d39d`，源树 `b0a72228cca3e97bf08cb7093396d22bc5d2bbe9`，基线 `ff43b5a09bf0f21fcb6995220f55596dbff0c65b`。宿主 x86-64 Linux 隔离容器，Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2、NASM 2.16.03；工具按主仓固定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 逐文件校验。以下为本地干净候选树的构建及宿主结果。无来宾运行或截图；若有启动回归，另记于同一提交目录。

## 结论与边界

- 默认关闭，打开 `PROCESS_TASKS=1` 时仅运行已显式登记的可信内核函数，启动时不自动创建任务。每个活跃槽关联一个 CPU 主任务、一份非活动 ELF 映射、一个独立 IPC 身份。普通 join 不能夺取主任务。监督者在原栈不再运行后按 FIFO 脱栈回收；结果只供当前父任务或接管它的控制台监督者收取一次。
- **不表示用户程序执行、普通用户进程抢占、跨进程 IPC 或完整 S3-PROC 通过**。未提供 syscall、用户态入口、权限授予、完整终止和信号处理、SMP、根卷、登录或持久文件支持。用户态未运行。未做真机和长期压力测试，未勾选里程碑。

## 构建

分别在新的干净检出执行。工具缓存只包含主仓 Makefile 指定且已校验的脚本与测试；无旧目标文件。

```sh
umask 077
export TZ=UTC LC_ALL=C
nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb
nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 all check iso usb
nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1 all check iso usb
```

| 配置 | 安装 PE / Live PE（字节） | Live 余量 | 结论 |
| --- | --- | --- | --- |
| 默认 | 476,672 / 1,019,392 | 12,288 | 通过，含 23 项 Python 检查 |
| PROCESS_TASKS=1 | 479,744 / 1,025,024 | 6,656 | 通过，含 23 项 Python 检查 |
| 三项紧凑组合 | 482,816 / 1,031,168 | 512 | 通过，含 23 项 Python 检查 |

介质 SHA-256：

```text
fdce63db8ec83e83a826701fd50577fc6eb9e013674d3966ef3b3d8b8ec39029 默认 MeridianOS-x86_64.iso
3267e4c2def9332a4c7dc445bac72e42cc53005f3188115d99197f43a18d1ca7 默认 MeridianOS-x86_64-usb.img
e518680977af054465dee67b030234ef8e06e47eebc5bfa02850a0d557172829 PROCESS_TASKS=1 MeridianOS-x86_64.iso
df54920dc7c281f4adc40f427641acbc75dd0eb8a1019da351fd7c4815eda7d1 PROCESS_TASKS=1 MeridianOS-x86_64-usb.img
d015290d352a7072c0ec2cd24e38b96a72c7e614f7e6340107f81666298f874d 三项紧凑组合 MeridianOS-x86_64.iso
a3acec69753119372bfa6217da72c60425fcce2edf9e04969cfc9b4b7cb35ced 三项紧凑组合 MeridianOS-x86_64-usb.img
```

紧凑组合未开启进程选项，不代表所有选项可同时装入 Live。手工复查 README、BUILD、bringup、design、decisions、roadmap，核对新增相对路径与标题、所有勾选项不变。检查 `git diff --check`、启用配置链接映射的进程与调度 glue；错误配置 `make -n VERSION=dev all` 分别附加 `PROCESS_TASKS=2`、`PROCESS_TASKS=1 EARLY_ELF=0`、`PROCESS_TASKS=1 IPC_ENDPOINTS=0` 都按预期拒绝。

## 宿主复现

主仓根目录运行 `bash "$fixture/run.sh" "$new_output_directory"`，fixture 为专项宿主夹具目录（本公开记录未上传运行器），第二参数为不存在的绝对路径。脚本只从主仓组装 first.asm 字节作为静态 ELF 数据，不执行它。使用实际 scheduler.c、memory.c、sched_policy、sync、slab、kvmem、early_elf、user_space、ipc 和 process 实现。Linux ucontext、静态内存、空内核根模拟、可控 tick 代替硬件上下文、映射后端、时钟和中断。无真实 CR3 切换、硬件抢占或 I/O。GCC 的 C 部分启用 UBSan，Clang 编译 C 对照；Rust 使用宿主目标，不作 Rust 插桩声明。

四组通过（两种 C 编译器各运行控制台轮询预算开、关两个版本）。每组关键结果：

```text
PASS admissions frame_rollback=11 stack_rollback=4 thread_cap=126 outsider=130
PASS detach FIFO=4 nonreturn=1 retry=4 no_slot_reuse=1
PASS held_expiry=1 bound_before_dispatch=1 adopted_before_resume=1
PASS parent_retry=1 inaccessible_before_cleanup=1
PASS family rounds=1024 waits=3083 cancel=128 timeout=256 orphan=256 preempt=128
PASS tasks=3083 collected=3083 allocated=34067 freed=34067 principals=3118 retired=3118 switches=6298 free=256/256 rejected=155
LIFECYCLE_PASS
```

`admissions` 覆盖无授权调用方、嵌套保护、时机不符、错误参数、ELF 截断、身份/地址空间/线程耗尽、分步分配失败；`once_and_retry` 覆盖待收与已退场的普通 join 拒绝、重复收取拒绝、结果占槽、无返回值退出、内核根暂不可用时的映射保留与重试；`deferred_and_live` 在保护区模拟时间片到期，验证创建函数返回前主任务已获正确身份、仍可运行的孤儿接管；`pending_cleanup` 验证真实父任务重试；`family` 对照取消、截止同刻、过期、立即可收、孤儿、抢占和恢复路径。分配、清零归还和 IPC 身份计数包含拒绝与容量探测，不是每个子项使用的页数。

## 完整日志摘要（SHA-256）

保留关键结果与全量日志摘要，不上传中间构建物。前一轮基于 `72a38efa28a7bd8f46fefb770c903c5823c37aa3`，树 `5259b963f58c866991efa018abb891617c8cd362`，已在本次重基后重新验证。预编译 early、process.rs、scheduler.c、main.c 目标与未解析符号检查通过；前一轮默认及启用构建均通过（Live 分别 1,018,880 和 1,024,512 字节），上一版夹具四组各 3,077 个任务均回收，最终版增加前述在途创建、仍可运行孤儿和清理失败重试。三个非法配置的非零退出均为预期结果，无产品失败。

```text
20b5ccd1cffda31c0b6620096a53b83d85884f9e6baf6b6c2df4f2cd58fc95ac  tty-default.log
6271de8332135f552372e69407dc1e8197b37dcc1d5697e369f0f824b373db01  tty-enabled.log
0bff2d115b9c50dde6590b74e2b27f35db5c9ca9ecd9ebafc58ca9d2145be51f  tty-compact.log
0a52e5d2d523b7903898bf0a91cfcd97c501f7324a6edeed37fc690bb402ab3d  host-b.log
67741c1a7da92167e8fa21b725a07cfb9eb7b23e64f7c0b28c05bdf2a9d4d145  review.log
d29105898a87c76875a9e94f200959d83eb79d108c325e8c144cba94de013a13  config.log
551be944c87282851df8cbc32232f1fa917d5b90e14f82ccd1efca8232fde6d6  bad.log
5d2e14f476997d61137e3e1530b3f6eae6b34575dab40c8508a4bafd0986e3fa  noelf.log
5d2e14f476997d61137e3e1530b3f6eae6b34575dab40c8508a4bafd0986e3fa  noipc.log
7172c7c059a6e27d4113dec065cdc268cca209421cde77fcfe1d0cccabb73d7c  preflight.log
edd4819b7e146751b95bfda4a49dd6dd4d92e3d15a8b3a42a9b1e8ec03e7c90b  default.log
20d6fdd7e1a9dd84f9e279620d6bf28e6943e9c773390f4796c73a5b4ca88272  enabled.log
1afe0e7edaf15ac07dbdf50a25ed5dfabdedde2bd7f8c205636ac55966e072d3  host-a.log
```

## 双固件启动与既有维护 TTY 调度回归

2026-12-26 UTC，精确候选源码树的默认 ISO 和 PROCESS_TASKS=1 ISO 各用 SeaBIOS 和 OVMF 冷启。每台 QEMU q35 TCG，单核 256 MiB、无网卡、无硬盘、只读 ISO，OVMF 使用一次性变量副本；独占时段逐台启动。EARLY_RUN=0。
来宾从串口读取启动信号，依次执行 version、ps、sched、ps、Alt+F2、echo VT2、Alt+F1、shutdown。QMP 断言 ISO 只读、写字节/写操作/flush 都为零。四台均通过，未在来宾主动创建进程任务或执行用户程序。

### default / bios

窗口：2026-12-26T02:08:57.388950+00:00 → 2026-12-26T02:08:59.349289+00:00，退出码 0，来宾 ISO SHA256 `fdce63db8ec83e83a826701fd50577fc6eb9e013674d3966ef3b3d8b8ec39029`。
实际 PNG SHA256 `9f6c67e1ede1ee9ee03a94fee30e4803e202315e492dd686b750c31c17881a29`，公开存档仅保留摘要。
光驱计数首尾：`{'rd_bytes': 1046528, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}` → `{'rd_bytes': 1046528, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}`。

- `serial.log` SHA256：`59e3404cf8e846a09b7490248573cc3b0045b0e261563ef2e12b8320810357f8`
- `kernel.log` SHA256：`7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81`
- `qmp.log` SHA256：`9814d3816e3badad5d0c65c4e35d65624612021a5504dd77699c6e24b95aaa70`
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

### default / uefi

窗口：2026-12-26T02:08:59.352783+00:00 → 2026-12-26T02:09:04.766639+00:00，退出码 0，来宾 ISO SHA256 `fdce63db8ec83e83a826701fd50577fc6eb9e013674d3966ef3b3d8b8ec39029`。
实际 PNG SHA256 `47314e1f142078d070c059985ad01da3d3b1dff95eb385ba942734436b60b050`，公开存档仅保留摘要。
光驱计数首尾：`{'rd_bytes': 1181696, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}` → `{'rd_bytes': 1181696, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}`。

- `serial.log` SHA256：`d84d09c764ed59281093e0cc010ee5b99cc9532253792f9540eaf30abe7444d1`
- `kernel.log` SHA256：`f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb`
- `qmp.log` SHA256：`56bcb930c554db4756af66ca9df688c3f75c0b2a9a62e4f809384553122e4b57`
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

### enabled / bios

窗口：2026-12-26T02:09:05.035873+00:00 → 2026-12-26T02:09:06.724774+00:00，退出码 0，来宾 ISO SHA256 `e518680977af054465dee67b030234ef8e06e47eebc5bfa02850a0d557172829`。
实际 PNG SHA256 `7f323ac1d90fa628f88ff622b30247b7491b7bed58286319dda77c2a6cf91606`，公开存档仅保留摘要。
光驱计数首尾：`{'rd_bytes': 1052672, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}` → `{'rd_bytes': 1052672, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}`。

- `serial.log` SHA256：`62b40916d543730f613f677cb521b75cd675b1165df4d02a98751741b36fb1bf`
- `kernel.log` SHA256：`7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81`
- `qmp.log` SHA256：`7865035801fc6dd051f3b56f578a40df21be6f4f4ad150ca5b0f8f9033a8bd06`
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

### enabled / uefi

窗口：2026-12-26T02:09:06.727269+00:00 → 2026-12-26T02:09:12.090545+00:00，退出码 0，来宾 ISO SHA256 `e518680977af054465dee67b030234ef8e06e47eebc5bfa02850a0d557172829`。
实际 PNG SHA256 `71708209304360ec57fd5d9d6598ffc6a3e56074ba2096369dd6443b238da093`，公开存档仅保留摘要。
光驱计数首尾：`{'rd_bytes': 1181696, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}` → `{'rd_bytes': 1181696, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}`。

- `serial.log` SHA256：`39af83932c9dcc975949eae71af7f40ba0ed0d8d545dfcecb253ea809fab098f`
- `kernel.log` SHA256：`f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb`
- `qmp.log` SHA256：`53b2f69db36489d9ed3720120b9e503052bfbc07bb3414c8cc04cbcf678a057a`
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

