# 3A-1 / S3-SCHED：`sched` 与存量工作线程

2026-12-24 UTC（北京时间 12 月 25 日）｜主仓 `c1ed186f00227a18b17dc582d855ada22c84a91c`，验证树 `855b48ce76750568840fbb285208bcb40198e419`。上游基线 `e78b42f682999bae6affd2552b1519eaba690cc1`；本地候选 `2f9c30eaa39e96410fbc6c1d03ec29213f7ff10b` 与公开提交同树，父树 `f0dde3bf44740dd28bb8903c0bf8a735b02c7e0b`。基线宿主及旧构建使用 `04be2c8bed5a4b0d21ba279c51b0a70678f59e0c`，与父树仅 README、设计文档有差别。

`sched` 的自检使用全局回收增量和空闲调度次数。合法后台计算可占满自检休眠的两个时钟节拍，其他线程也可能同时回收自己的子线程，两个现象都会让原命令误报 FAIL。**仅调节 Shell 入口**：BSP 协作控制台用只读的工作线程计数判断是否独占。就绪、正在运行、睡眠、阻塞或退出待回收的槽位均报告 `SCHED demo BUSY: worker slots in use`；不触发演示，不接管其他线程。控制台和 idle 不计入，快照失败仍报 FAIL。调度器、回收、同步和时钟实现不变；未发现可据此声称的资源泄漏，不勾选整个里程碑。

## 宿主对照

Linux x86-64 容器，GCC 14.2.0、glibc 2.41、Rust 1.85.1。`bash inputs.sh`、`bash run.sh {base|fixed} default`、`bash pair.sh {base|fixed} {default|budget}`（花括号代表分别执行）；C `-std=c17 -O2 -Wall -Wextra -Werror -fsanitize=undefined -fno-sanitize-recover=all`，Rust `--edition=2021 --emit=obj -C panic=abort -C opt-level=2`。用实际 `tty`、`shell`、`shell_tools`、`scheduler`、`sync`、`sched_policy`、模块注册；输入逐字经过两个 TTY 和 Shell 轮询，非 `OS_SHELL_HOST_TEST` 命令分支。上下文用 `ucontext`，计时、页/栈与分配接口由宿主模拟，文件和语言模块关闭，非真实设备。固定 `make check` 的 Shell 模拟器不含负载接口，未用其结果代替本专项。

- 两种策略分别对照：每 VT 三档计算线程各一次、一个无关子线程被其所有者回收。旧版各 8 个误报（退出码 1）：`ABABAB reclaimed=2 idle=0 ticks=2` 或 `reclaimed=3 idle=1 ticks=2`；新版各 8 次 BUSY，入口前后线程分布、切换次数、栈代数和模拟时钟不变，未尝试分配。两个 VT 共 4 次空闲 PASS、4 次第一或第二个任务实际分配失败后的 FAIL，旧新输出逐字一致。
- 默认版另交替两 VT 跑 64 轮，包含睡眠、信号量挂起、等待 join、退出未回收等。512 BUSY，66 空闲 PASS，128 次真实返回空指针的宿主分配故障仍 FAIL；836 次 join，100,237 项检查，收尾仅 idle 栈且堆对象为零。故障注入不是让客机耗尽内存。

```text
QUIET: SCHED trace=ABABAB reclaimed=2 idle=1 ticks=2 | SCHED demo PASS
ALLOC: SCHED trace=BBB reclaimed=1 idle=1 ticks=2 | SCHED demo FAIL
ALLOC: SCHED trace=AAA reclaimed=1 idle=1 ticks=2 | SCHED demo FAIL
PARKED / JOINING+PARKED / SLEEPING / EXITED: SCHED demo BUSY: worker slots in use
```

## 构建与静态检查

两份干净检出（313 文件），缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的 11 文件和宿主 19 个工具已核对。GNU Make 4.4.1，Clang/LLD 19.1.7，NASM 2.16.03，mtools 4.0.48，dosfstools 4.2，xorriso 1.5.6。各配置单独执行 `nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [选项] tools`，再以 `all check iso usb` 替换 `tools`。均通过 5 个 C 测试与 23 个 Python 测试；`python3 -B static-check.py` 核对 PE/PDB 配对、ISO 路径、两种 El Torito 入口及 USB 双入口的 5 份 Live 字节与双 FAT。

| 配置 | 安装 PE | Live PE | 1,031,680 B 余量 |
|---|---:|---:|---:|
| 默认 | 476,160 | 1,017,856 | 13,824 |
| `RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1` | 481,792 | 1,029,120 | 2,560 |

相对旧默认 Live 增加 512 B，安装 PE 大小未变。81 个对象中 31 个完全相同，48 个差异仅位于 COFF 时间戳，另两个是 `shell_tools.c.obj` 和包含安装 PE 的 `payload.obj`。`test-shell` 与配置文件逐字相同。以上为静态证据，不等于启动 USB 或运行紧布局。

## 受控 Live 仪表

默认系统没有稳定常驻的后台线程。只在仓外通过附加 Makefile 和 `-include ../probe.h` 编译替代的 Live `main.c`，复用默认版其余 78/79 个链接输入（含内嵌安装载荷）。原 81 个对象、安装 PE/BIOS、默认 ISO 和 USB 摘要未变。`python3 -B build.py entry`、`python3 -B build.py build verify`：实际执行 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 -f Makefile -f ../probe.mk sb-list build/live/BOOTX64.EFI` 及同参数 `iso`；只制作一张仪表 ISO，Live 1,020,416 B，余 11,264。`xorriso -extract`、`fsck.fat -n`、`mcopy` 核对 ISO 主路径、ESP、Legacy 偏移 18432 字节；无额外 USB。

外置 main 的轮询包装不读写命令文本，不代答 Shell。首个 VT1 正常命令后建立一个协作线程 `sbwait`，有界信号量等待 9,000 个 PIT 节拍；第二个 `hostname` 完成后正常释放，要求实际 EXITED 后零期限 join 一次、再次返回 INVALID。仅 COM2 记录状态，命令结果来自 COM1/屏幕。`bash host.sh` 首次因宿主未用函数 `pulse` 遇 `-Werror`，删除该宿主辅助函数后正常路径 1,707 检查；另一次故意不释放，等待到期先回收再按预期停止（`SB FAIL phase=2`，宿主退出码 7），没有将负例算成成功演示。此到期对照仅宿主。

## 双固件：同一张仪表 ISO，两次启动均通过

2026-12-24 18:53:57–18:54:07 UTC，`bash approved-window.sh approved-bios-uefi-once`（冻结首错停止、单次执行）。`qemu-system-x86_64 -machine q35,accel=tcg -smp 1 -m 256M -nodefaults -device VGA -nic none -no-reboot -display none -S -qmp stdio`，仅只读 IDE CD，无硬盘和网络；SeaBIOS 后 OVMF，后者使用独立变量快照。主机无 KVM。QMP 启动后、等待中及收尾均检查光盘只读和统计，关机后再验 ISO 摘要。固件、执行器、输入清单及完整原始日志的 SHA-256 见 [sched-busy.tsv](sched-busy.tsv)。记录名为逻辑标签，不含宿主绝对路径。

1. VT1 串口 `hostname`，PS/2 `ps` 和 `sched`；Alt+F2 切 VT2，串口 `sched`、`ps` 与 `hostname`。两 VT 各见一次 `SCHED demo BUSY: worker slots in use`；两个 `ps` 都是 `THREAD sbwait id=3 state=parked runs=1`、`SCHED cooperative reclaimed=0`。COM2 在每次 BUSY 前后核对工作线程、控制台和 idle 的派发次数均未变。
2. VT2 正常命令完成后信号量释放，线程从 `ready` 到 `exited`，`runs=2`，退出未回收时仍保留五页。`JOIN=1 stale=invalid workers=0` 后原页数恢复。VT2 PS/2 `sched`；串口 Ctrl+] 再按 1 切 VT1，串口 `sched`。四次空闲演示均为 `SCHED trace=ABABAB reclaimed=2 idle=1 ticks=2` 和 `SCHED demo PASS`。
3. VT1 最终 PS/2 `ps` 仅见 console、idle，累计回收 5（后台 1 + 两次自检各 2）。两张原生 PNG 均目检，仅保留摘要，VT1 同屏可见挂起、BUSY、空闲 PASS 及最终 `ps`；VT2 由串口记录核对。两次 `shutdown` 正常退出，未重试。

| 固件 | 空闲页：初始 → 挂起 → join 后/结束 | 等待 PIT ticks | CD 读取 B | 写 B / 写次数 / flush | 关机 |
|---|---|---:|---:|---:|---|
| SeaBIOS 1024×768 | 63,987 → 63,982 → 63,987 | 89 | 1,048,576 | 0 / 0 / 0 | ACPI S5，rc=0 |
| OVMF 1280×800 | 51,933 → 51,928 → 51,933 | 91 | 1,181,696 | 0 / 0 / 0 | UEFI ResetSystem，rc=0 |

未以该仪表替代未改入口的启动回归。这里没有运行默认/紧布局原盘、USB、真实设备、用户进程或多核测试。误报前后对照、分配故障、未按期释放只在宿主验证；客机验证的是默认配置的实际 Shell 和调度器处理受控后台线程的行为。
