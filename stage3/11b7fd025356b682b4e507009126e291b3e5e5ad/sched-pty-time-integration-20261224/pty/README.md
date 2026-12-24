# 3A：可信内核 PTY 主端整笔输入就绪

2026-12-24 UTC，独立本地候选。实际验证基线 `f93781b30445c609c0c19268be6288d7e54acfdb`；最终候选 `e3b2720f2848c67326268d810376269b2568500a`，树 `7471a103568a7b5a259c2da7e8e6ffb8768d99d1`。对照 `04478f24a4471a384fbda8bbc347ac054703d3ac` 只少了单个 PTY 单元开启时的体积优化。按 `11b7fd0` 的瘦身规则整理证据；这些运行不替代合入后或其他配置的验证。

## 范围与构建

- 默认关闭。开启 `PTY_INPUT_READY=1` 后，已获得完整 72 字节表的可信主端可为 1–64 字节输入观察两环的可写条件，不保留正文、不预留位置、不自动写。模式切换或任一端关闭终结旧来源；行模式下成功主端编辑也终结预演。老表前缀和维护 Shell 不变。未验证用户态、登录、终端会话、作业控制、真机或 3A 整体验收。
- 隔离 Linux x86-64 容器；Clang/LLD 19.1.7、Rust 1.85.1、GCC 14.2.0、NASM 2.16.03、Python 3.13.5。工具固定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，预置缓存按 11 项 SHA 复核。
- 独立干净检出，各配置均执行 `make VERSION=dev [选项] tools` 及 `make -j2 VERSION=dev [选项] all check iso usb`。七组均通过 23 个脚本测试、五个宿主测试程序和双固件介质构建。下表为 Live PE 文件字节，上限 1,031,680。

| 配置 | 最终 | 对照 |
| --- | ---: | ---: |
| 默认 | 1,020,928 | 1,020,928 |
| PTY_INPUT_READY=1 | 1,018,880 | 1,026,048 |
| 上项再开 PTY_LINE_CLEAR=1 | 1,018,880 | 1,026,048 |
| 仅 PTY_WRITABLE=0 | 未测 | 1,020,416 |

默认两种 PE 的节大小、RVA、.text 和原始 PTY 对象与基线一致，不代表完整镜像逐字节一致。仅开启时 PTY .bss 从 2,128 增至 2,256 B，Live SizeOfImage 从 5,074,944 变为 5,070,848 B。9 轮交替测量每项 65,536 次，写读 CPU 中位 5,073→6,234 ns、只预演 4,556→4,655 ns、组合 13,796→9,575 ns；波动显著，不据此声称提速。

## 宿主与初轮失败

- 外部夹具命令：`bash tools/host.sh`、`bash tools/host-s.sh`、`python3 -B tools/negatives.py`、`bash tools/switch-v2.sh`、`bash tools/benchmark.sh`。真实注册表、事件集、PTY、TTY 分类与编辑器，C 驱动 ASan/UBSan，Rust 对象未加 sanitizer。两版各 Ctrl+U 开关各 32,768 组独立模型；四对隔离、回显背压、失败回滚、停用/重启、模拟唤醒/取消/超时、48/56/64/72 字节表通过。拒绝 13 个非法组合，另有 7 个合法解析。
- `host01`：模拟等待时已释放租约，测试生产者错误地沿用空指针；改为重新获取和释放。`host02`：容器不支持 LeakSanitizer，后续用 `ASAN_OPTIONS=detect_leaks=0:halt_on_error=1`，保留 ASan/UBSan，不声称通过泄漏检测。`switch`：同目录重新构建的 C 对象完整摘要不同，复核仅 COFF 时间戳偏移 4–7 不同。均保留失败摘要及关键行，未为夹具改变内核。

## 来宾

环境：Q35 TCG（QMP 确认）、单核、256 MiB、无网卡，SeaBIOS + OVMF。独占窗口内依次运行。

| 模式 | BIOS | UEFI |
| --- | --- | --- |
| 最终版外部夹具（核验数；空闲页前=后；PIT tick） | 32844；63956；43 | 32844；51901；125 |
| 对照版外部夹具（核验数；空闲页前=后；PIT tick） | 32844；63954；24 | 32844；51899；22 |

- 2026-12-24 08:59:34 至 09:02:59 UTC，串行 12/12 首轮通过。命令 `MERIDIAN_VM_WINDOW=approved flock -n <共享锁> bash tools/guest-matrix.sh <配置-固件-介质-轮次> ...`（隔离环境，测试窗口已批准）。`stock` 默认与 `ready` 开启主端预演，各执行 `make VERSION=dev [选项] smoke-bios` 和 `smoke-uefi`；冷启动、重置、受控临时盘读写还原与预期 #UD 隔离均通过，不能据此称 smoke 零写。
- `ready` 原版 Live ISO/USB 和两个独立测试 ISO 的双固件运行使用存档 `268a37e` 中原有的 `python3 -B boot.py <记录目录> <bios|uefi> <build> default <iso|usb>`。8 组 COM1、PS/2 双 VT 与 RAMFS 通过；启动介质和临时盘全程至最后一次检查均为零写、零 flush，摘要不变。未测关机。
- 外部夹具命令 `bash tools/fixture.sh ready probes`、`bash tools/fixture.sh exact probe2`。只在测试 Live 入口中调用原模块初始化后、进入控制台前，使用服务表测试真实工作线程的停放、阈值唤醒、模式终结、两环原子编辑与重试。各 4,096 轮预演、提交、读回与重用；与各自产品相比，普通 PE、PTY、事件集、模块服务对象逐字节一致。计时为 100 Hz PIT tick，不含前两项唤醒；优化后的两次用时更长。主机负载波动很大，UEFI 两轮完整运行分别约 44.8 和 7.1 秒，不能归因为单一优化参数。
- 本地逐张校验 52 个屏幕帧；本补充不再附图，仅保留关键段及摘要。接口证据见 `key.log` 中的来宾 COM2 摘录，截图只证明控制台可用。全量日志只记录 SHA-256 和所属用例结论，RECORD 表示环境、符号或测量记录。主仓未添加测试代码，本记录不含外部夹具、二进制或完整日志。
