公开审阅提交 [`7c61985`](https://github.com/KSL-SERVER/MeridianOS/commit/7c619854466d0f90f49b78396a6ae89c8cf18536)，源码树与下述实测一致。主仓 main 未改、未启动远程 CI、未发版。

# 3A-4 / S3-RUNTIME-3：显式泵送的独立 PTY 查询

2026-12-24 UTC，Linux x86-64 本地隔离容器。实测提交 `abbd6f5109b219b77b61fb1df300b671a6035f48`，树 `0f0c4bbe61835d9c7d0d0f16df6931cbf84dfeb9`，父 `2093a388ec9684863b7b2e62558f96267e2c0fd2`。只验此树的可信内核前置；不勾选 PTY 会话或整个 3A。

- `PTY_TTY_QUERY=1`（默认关，依赖 `PTY_PAIRS=1`）在 v1 表尾增加 `open_query`、`step_query`，全表 88 B，旧前缀不变。可选事件槽未编入时为 NULL；调用者检查长度和函数指针。
- 只给可信单 BSP 线程一个新主端；从端无可提交的所有者。调用者写自己的字节，显式推进一行，再从原主端按流读取。私有 TTY 不回显，不挂到现有 PTY、VT、串口、键盘、登录或通用命令执行路径。精确匹配 `uname` 或 `version`，回同源静态文本，其他行一律 `Use uname or version.`。不是用户态 Shell、认证、会话组或作业控制。
- 仅可打印 ASCII、BS/DEL、CR/LF，两个终止符分别结束一行。128 B 原始队列含擦除字节；末尾未提交时留一格。`EMPTY` 保留未完成行；`FULL` 不消费请求、不泄露部分回复。主端关闭丢弃双向队列，旧代及事件退役。

## 构建与旧 ABI

固定工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，经 `make tools` 校验；Clang/LLD 19.1.7、Rust 1.85.1、GCC 14.2、NASM 2.16.03、xorriso 1.5.6。父版默认、候选默认和候选 Q 单开分别干净构建；其余在同一候选目录按表顺序增量切换。各行 `all check iso usb` 通过；每行 23 项 Python，另有 surface、boot-map、tty、console、shell，唯 SHELL_TOOLS=0 按规则跳过完整 Shell 测试。

Q=`PTY_TTY_QUERY=1`，I=`PTY_INPUT_READY=1`，C=`PTY_LINE_CLEAR=1`。除注明外 VERSION=dev。单位字节，BIOS 上限 1,031,680。

| 配置 | 普通 PE | Live PE | Live 余量 |
|---|---:|---:|---:|
| 父版默认 | 477,184 | 1,019,904 | 11,776 |
| 候选默认 | 477,184 | 1,019,904 | 11,776 |
| Q | 479,232 | 1,024,000 | 7,680 |
| Q + I + C | 477,696 | 1,020,416 | 11,264 |
| I + C（旧组合） | 475,648 | 1,016,832 | 14,848 |
| Q + EVENT_SETS=0 SHELL_TOOLS=0 | 398,336 | 861,696 | 169,984 |
| PTY_PAIRS=0 | 469,504 | 1,004,544 | 27,136 |
| RAMFS_PAGES=1 RAMFS_TIMES=1 | 482,816 | 1,030,656 | 1,024 |
| EXT4_DIR_DIAG=1 LIVE_RESOURCES=1 EXT4_RSC_CHECK=1 | 477,184 | 1,030,144 | 1,536 |
| Q + C + 48 字节版本号 | 479,744 | 1,024,512 | 7,168 |

- 默认与父版两个 PE 的 .text 及 PTY 对象逐字节相同。普通 PE 不同 8 B，仅 RSDS 标识；Live 不同 20 B，均属自身或内嵌 PE 的 RSDS 及内嵌校验（重算 cksum）。默认并非整镜像相同。两组临界 RAMFS/ext4 配置均未另开 Q，不外推任意组合。
- Q 单开 Rust 沿用 O2，仅新 C 适配器用 -Oz。I 原本就让 PTY Rust 单元使用 opt-level=s，因此 Q+I+C 小于 Q；与 I+C 同口径比较，Q 净增 3,584 B。未抬限或裁默认。预研 pilot1 曾对整个 PTY 试 s（1,017,856 B），已撤；pilot2 恢复 O2（1,025,024 B），finalq1 复用记录缓冲后为 1,024,000 B，其普通/Live PE、BIOS 盘、ISO 和 USB 五项 SHA256 与冻结后独立干净构建一致。
- 核 PE 无导入、map 符号和表项、可选空槽、C/Rust 连接；PTY_PAIRS=0 无 PTY 符号。7 组错误开关均如期拒绝。旧公共表布局、Shell 文本源、文档标题/链接/勾选项/围栏检查通过。
- 候选默认 ISO SHA256 `28df14acdb769fe0247bc57f9b042939d08ca0bfea297f14dfa6e40c321082dd`，Q 单开 ISO `e7c4576e38d612d725a41532c7011fc69d26e72f9fe62a88a9a2fab168cee19c`，Q 单开 USB `3233123c7107212ed187aa784ae5b291e4a0a25afc9373326bf7b8886ef4f1e4`。

## 仓外宿主验证

- 链接真实 Rust 模块注册、PTY、事件集合、TTY 分类器和产品 C 表；抢占/调度钩子用替身。GCC ASan+UBSan 覆盖主夹具、TTY 和查询 C 文件，Rust 及表封装未插桩，未测内存泄漏。预研 host1/2 与最终 host3 均通过，不重复累计。
- Q 配合可读、可写、输入就绪、清行的 8 种合法开关组合，每组同一种子 131,072 步，三对并存逐步对照普通数组模型，共 1,048,576 步（不是不同样本数）。测跨主端隔离、无回显、保留位、拒非法字节、四槽满、前后缀、错代、停启、事件、环绕与连续 1,024 次 FULL 后读至恰可重试。48 字节版本号产生 74 字节回复，整条入队、可分读；另核对两份 C 对象和普通/Live PE 的实串，均为新版本。
- 另在无 PTY 事件配置对 CR/LF 及每种可打印字节或 BS/DEL 重复 0–127 次测 24,832 条固定提示，另 976 条经擦除后精确匹配；普通原始 256 字节、规范行、回显、可选清行和 EOF 另测。用父版 pty.h 单独编译同一旧对象，Q 单开、全事件+清行、无 PTY 事件三组各 1,024 次普通开关/收发/排空，私有请求一直待发；可用事件按旧约校验，最后私有回复不变。

## SeaBIOS / OVMF 只读 Live 4/4（不是 make smoke）

2026-12-24 14:49:25–14:50:10 UTC 单一独占窗口，顺次 4 台、无补跑。Q35、TCG、1 vCPU、256 MiB，无网络和真盘。ISO 和 2 MiB 合成 Virtio 盘均只读；OVMF 使用私有变量副本。只启动 Q 单开原样 ISO 和相同树的外置调用者 ISO，各双固件；原样没有自动调用。

| 固件 | TTY1 两次 ticks | 光驱读字节 | COM2 探针 |
|---|---:|---:|---|
| 启用原样 SeaBIOS | 34 → 382 | 1,050,624 | 无 |
| 启用原样 OVMF | 37 → 370 | 1,181,696 | 无 |
| 外置调用者 SeaBIOS | 37 → 387 | 1,058,816 | PTQ PASS 0 57 |
| 外置调用者 OVMF | 48 → 397 | 1,181,696 | PTQ PASS 0 57 |

- 外置调用者在模块注册后、正常 TTY 泵前运行，仅 main.c.obj 有别，其余 78 个通用对象及 Live storage/install 对象与原样完全相同。原样 PE 不含探针标志。外置初稿 Live 1,032,192 B，超限 512 B，`bios_image.py: error: PE exceeds the BIOS payload limit (1031680 bytes)`，make 退出 2，未启动。只给 4 个仓外函数加 minsize，产物 1,031,168 B（余 512 B），ISO SHA256 `e6a7969570fba28a08c5f4ba688e5a473536ffe2a12b8acb856f95457774e225`。未改产品、未调整上限。
- 外置两机各 `PTQ PASS 0 57`（失败行 0、断言 57 个），含两对独立合成字节、错主/私有端拒绝、拒绝含非法字节的整批写入、分段擦除、双静态结果和固定提示、可读/关闭事件、连续 FULL 后完整重试、旧代失效、普通原始/规范行及 EOF。合成标志 query-only 与用法提示未见于 COM1/2，COM1 无探针诊断。仓外宿主同一调用者亦 57 项通过。
- 各机逐字核对串口和 PS/2 交互：TTY1 ticks、tty、Ctrl+C；Alt+F2 切 TTY2，hostname → meridian、echo isolated → isolated；串口 Ctrl+] 1 回 TTY1，ps 仅 console/idle，reclaimed=0；uname → Meridian OS x86_64，version → Meridian OS dev (TTY ABI v1)，ticks 后提示符恢复。每机 33 次 QMP send-key、1 次 screendump。4 张真实 PNG 逐张本地目检（VBE 1024×768 / GOP 1280×800），见取消、ps、两个静态结果、末次 ticks 和提示符；本批仅存文字和摘要。
- `VIRTIO-BLK: FAIL read-only disk`、`MODULE unavailable id=6 status=-7`，按预期退至 RAMFS。首末 QMP 均为两介质写字节、写次数、flush=0，合成盘读字节=0；介质 SHA256 前后不变。每机由宿主在断言后 SIGTERM 收尾，并非客机关机。无其他客机，释放锁时 QEMU=0。未测存储服务、USB/安装盘启动、其他配置启动、KVM、真机、SMP 或 IRQ 上下文调用。

## 命令与证据

```sh
nice -n 19 make -j1 tools
nice -n 19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [表中开关] all check iso usb
python3 -B ../tests/audit.py
python3 -B ../tests/audit.py std
python3 -B ../tests/doc.py
nice -n 19 bash ../tests/host.sh 1-1-0-0-dev 1-1-1-1-v1111111111111111111111111111111111111111111.0.0 1-1-1-0-dev 1-0-0-0-dev 0-0-0-0-dev 0-0-0-1-dev 1-1-0-1-dev 1-0-0-1-dev
nice -n 19 bash ../tests/legacy.sh 1-1-0-0-dev 1-1-1-1-dev 0-0-0-0-dev
nice -n 19 bash ../tests/sweep.sh
nice -n 19 bash ../tests/probe_host.sh 1-1-0-0-dev
nice -n 19 make -j1 -f Makefile -f ../tests/probe.mk VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PTY_TTY_QUERY=1 tools all iso
bash ../tests/live-env.sh check
bash ../tests/live-env.sh run  # 已预告的独占窗口
python3 -B ../tests/post.py
```

`tests` 为本批仓外夹具，非产品路径；宿主组合依次为可读、可写、输入就绪、清行与版本。48 字节版本为 v 后接 43 个 1，再接 .0.0。命令按用途列出，开关位置为占位。原始日志、夹具、帧和固件的 SHA256 见 `pty-tty-query-sha256.tsv`；不附构建物或原始日志。汇总脚本草稿有一处正则引号错误，离线语法检查发现后修正，未影响产品或客机测试。
