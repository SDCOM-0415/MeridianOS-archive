# 3A-1 S3-SCHED-1：可运行负载与终端服务间隔

2026-12-24 UTC，独立 Linux 容器、x86-64、单 BSP；主仓 e79cdd7db3ac7e7fec93dccce01af3828fe84c74（树 dd6e8d79ec43234ea112fe2969b57ee4c1496c15）。**诊断完成，不是调度项验收通过**。同一张外置 Live ISO，SeaBIOS、OVMF 各一次，机内先低载再高载。高载每个串口字节均有应答，但明显超过一秒；未见永久饥饿、丢字或卡死。未改变产品或勾选里程碑。OVMF 低载也有 2 个字节超过 12 tick 所对应的墙钟时间，但该阶段客机服务间隔至多 8 tick，不能把墙钟抖动全归因于调度。

## 实测

| 环境 | 负载 | PIT n | PIT p50/p95/max | PIT >12/>100 | COM1 n | COM1 p50/p95/max ms | COM1 >12/>100 对应时长 | CPU tick | 协作轮数 | 最少心跳 | 回收 | 前后空闲页 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SeaBIOS | 低 | 12 | 6/6/6 | 0/0 | 9 | 59.461/66.254/66.254 | 0/0 | 72 | 12 | 1509336 | 4 | 63986 |
| SeaBIOS | 高 | 12 | 375/375/375 | 12/12 | 9 | 3769.933/3876.049/3876.049 | 9/9 | 4500 | 12 | 3526682 | 126 | 63986 |
| OVMF | 低 | 12 | 6/8/8 | 0/0 | 9 | 77.649/262.052/262.052 | 2/0 | 72 | 12 | 362364 | 4 | 51931 |
| OVMF | 高 | 12 | 375/375/375 | 12/12 | 9 | 3774.798/3949.603/3949.603 | 9/9 | 4500 | 12 | 6856100 | 126 | 51931 |

每个阶段的每个 COM1 字节均单独发送并等待确认，列为主机单调时间的毫秒值。两个切换键另列，不计入 9 字节。普通字节等该字节回显，CR 等完整 tty 结果和下一提示符，^C 等 Interrupted 和提示符；PS/2 从 QMP send-key 到相应 VT 标记与提示符。每次确认之后尽快再发，因此偏向测量完整轮转等待，不代表随机到达、多字节吞吐或平均打字速度。

| 环境 | 负载 | VT1 t | t | y | CR | Alt+F2 | VT2 t | t | y | CR | ^C | Alt+F1 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SeaBIOS | 低 | 58.733 | 60.861 | 56.722 | 66.254 | 56.693 | 56.623 | 59.461 | 62.555 | 59.557 | 59.461 | 58.804 |
| SeaBIOS | 高 | 3768.519 | 3876.049 | 3794.82 | 3769.933 | 4136.74 | 3779.621 | 3767.812 | 3821.142 | 3749.922 | 3759.498 | 3814.124 |
| OVMF | 低 | 92.111 | 262.052 | 123.674 | 76.884 | 55.804 | 60.804 | 61.245 | 77.649 | 88.15 | 64.249 | 61.174 |
| OVMF | 高 | 3774.798 | 3777.514 | 3750.959 | 3751.213 | 3747.761 | 3949.603 | 3789.798 | 3750.575 | 3761.723 | 3788.793 | 3749.322 |

- SeaBIOS 低：PIT 直方图 6×12，18→90。
- SeaBIOS 高：PIT 直方图 375×12，92→4592。
- SeaBIOS 用时 49.297 秒，最低采样余量 461.414 MiB，ISO/合成盘的读字节数 1048576/0，测量前后相同。
- OVMF 低：PIT 直方图 6×8、7×3、8×1，19→96。
- OVMF 高：PIT 直方图 375×12，100→4600。
- OVMF 用时 58.853 秒，最低采样余量 461.363 MiB，ISO/合成盘的读字节数 1181696/0，测量前后相同。

PIT 由 src/arch/x86_64/clock.c 的 1193182 Hz / 11932 和 include/os/interrupts.h 的 100 Hz 名义值定义。12 tick 取自 src/kernel/console.c 的 MENU_GAP（菜单转义序列判定约 120 ms，不是普通键 SLA）；100 tick 约 1 秒，为交互观察线。严格大于计数，主机时长比较用实际除数，分位按最近秩向上取整；每组 n=9 时 p95 即最大值。PIT 服务间隔和主机应答是两类样本：后者包含调度、虚拟设备、显示、串口和主机约 1 ms 轮询，不等于客机时钟。单次通过不保证实时性。

## 方法与校验

- 测试器只在 Live 的 src/kernel/main.c 单元预包含独立 probe.h 并使用 -Oz；原终端循环每转先轮询输入和两路 Shell，尾部从上次尾部到本次尾部计 PIT；首个间隔从工人全部就绪时算，含门控及仪表开销。COM2 只记诊断，COM1 是原命令和回显。原 src/kernel/scheduler.c 的环形挑选和 src/kernel/console.c 的每次最多一字节均未替换。
- 上电在 VT1 用 hostname 触发，低载 3 个可信 CPU 工人权重 1/2/3，高载 125 个权重均为 3，均加 1 个协作让出线程。CPU 工人只累加计数并读取时钟，不主动让出。工作栈 16/504 页，预算 512 页，上限 126 工人。每组首轮后 VT1 tty+CR、Alt+F2、VT2 tty+CR、^C、Alt+F1。每 CPU 工人检查优先级、非零心跳、抢占数等于轮数、累计 PIT 等于权重乘轮数，协作线程每轮前进，采样 idle 增量为 0。顺序 join，检查过期 ID、占用数清空、空闲页归还；末尾 ps 只余 console/idle，hostname 正常。
- 直接复用默认构建的 78/78 普通对象和 Live storage、install、payload；普通 PE、BIOS 镜像均逐字相同。主仓 313 个受控文件按 Git blob 完整复核。默认 Live 1,019,904 B，仪表版 1,021,952 B，余 9,728 B；三处 PE 与 ISO 核对。既有 2 MiB 内建合成盘和 ISO 仅只读，临时 OVMF VARS；QMP query-block 确认 ro，query-blockstats 双盘前后零写、零 flush，媒体 SHA 不变。只读合成盘预期 VIRTIO-BLK: FAIL read-only disk，FAT32 模块 unavailable id=6 status=-7，回退 RAMFS。无 USB、真实盘、网络或用户态任务。
- Q35 TCG、1 vCPU、256 MiB，SeaBIOS VBE 1024×768 / OVMF GOP 1280×800。COM2 自退上限每阶段 9,000 tick，join 期限 300 tick；宿主启动上限 85 秒，单应答 15 秒，单机 180 秒。全程串行锁，结束核对无残余与重新取锁。实际帧各一张 PNG，二者的 TTY1 可见两次 tty、reclaimed=130、meridian 与新提示符；图像仅作交互恢复佐证，时延依序列计量。
- 早先公开存档 e7739a4244bdc03198c122718bfcad0da2b797d7 是少量工人长跑，本批补以高并发交互，不将历史模型的 375 tick 当作实测。无 SMP、生产日常负载外推、严格实时性或里程碑通过主张。

关键段（B：阶段、CPU 数、起始空闲页、起始 tick、既有回收数；Z：阶段、轮数、协作次数、CPU tick、心跳总数/最小值、本次回收数、结束空闲页）：

~~~
SeaBIOS LAT B 1 3 63986 18 0
SeaBIOS LAT Z 1 12 12 72 9687601 1509336 4 63986
SeaBIOS LAT B 2 125 63986 92 4
SeaBIOS LAT Z 2 12 12 4500 661666227 3526682 126 63986
SeaBIOS LAT PASS 2 0 / SCHED cooperative reclaimed=130
OVMF LAT B 1 3 51931 19 0
OVMF LAT Z 1 12 12 72 3492558 362364 4 51931
OVMF LAT B 2 125 51931 100 4
OVMF LAT Z 2 12 12 4500 1038046017 6856100 126 51931
OVMF LAT PASS 2 0 / SCHED cooperative reclaimed=130
~~~

## 宿主对照和失败记录

早期小宿主基于 93b70fe89804e27bf6f189646c2413ac5c08acd4。与本批相比，46 个调度、终端、时钟等直接源码 blob 不变，83 个来自依赖文件的输入中 vfs_read.h 和 shell_help.h 变化；默认模块配置相同，RAMFS_SHELL_COMMIT 关闭。对比 78 普通对象及 Live storage/install，31 个完全相同、45 个仅 COFF 时间戳变化、4 个额外差异仅在调试节，非调试节内容与重定位相同。宿主使用 GCC 14.2.0、rustc 1.85.1，原 C 调度、console/TTY、Rust 策略、同步和行规程，以 ucontext、合成 PIT、假串口/键盘及文本接收端遍历每轮所有整数相位，交替让出和等待，不是启动或真实 Shell。

- host01：链接时遗漏 os_clock_counter_v1，失败。host02 仅补链接原 clock.c 的宿主测试后端，UBSan 通过：7 档 3/4/5/33/34/125/126 个 CPU 工人（末档无协作线程），10,857 轮、987 相位、8,883 字节、336 回收、11,986,146 检查。低载 54 字节 p50/p95/max=3/6/6 tick，125 高载 3,375 字节 188/357/375，>12 与 >100 分别 3,267、2,475。34 个高权重工人模型为 102 tick；未声称已实机定位临界并发数。
- telemetry01 与初始化防错后的 telemetry02 均通过，后者 18,807 检查。score01 的跨阶段乱序负控未被拒绝，测试器判失败；补严格阶段顺序后 score02 拒绝 21 组负控并校验阈值边界，方执行客机。双启动均首次运行，测量未发现终端无进展；高载慢响应是待解决风险。
- 临时独立目录执行：bash model.sh host02；bash measure_host.sh telemetry02；python3 -B score.py；LAT_BUILD_WINDOW=approved nice -n19 python3 -B guard.py（实质为固定 tools f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da，nice -n19 make --no-print-directory -j1 -f Makefile -f ../probe.mk VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 tools all iso）；bash live-env.sh check；LAT_GUEST_WINDOW=approved bash live-env.sh run。未做全产品洁净重建或默认产品新回归。
- SHA-256 见 checks.tsv。完整日志、媒体、中间物不入仓。
