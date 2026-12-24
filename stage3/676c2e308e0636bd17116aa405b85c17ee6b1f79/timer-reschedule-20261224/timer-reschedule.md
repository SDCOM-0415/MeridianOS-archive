公开审阅提交 [`676c2e3`](https://github.com/KSL-SERVER/MeridianOS/commit/676c2e308e0636bd17116aa405b85c17ee6b1f79)，源码树与下述本地实测完全相同；未改主仓 main、未触发远程 CI、未发版。

# 3A-1 / S3-TIME-2：单次定时器与事件来源原地改期

2026-12-24 UTC，本地隔离 Linux x86-64 容器。验证提交 `2093a388ec9684863b7b2e62558f96267e2c0fd2`，树 `674f585e5d346dd410347b95f518fd0b1d5e5e73`，父 `1e3f6558074e9ab3c0fef9fd21587610417762ab`。仅可信单 BSP 内核；不是用户态接口、实时保证、周期定时器、真机或 SMP 验收。不勾选 S3-TIME-2 或阶段 3A。

## 变更和判定

- 事件集合的 8 个来源或底层队列的 32 个待发槽满时，先登记新来源会失败，先撤回再登记则失去旧标记。新增 `os_timer_reschedule_v1` 与 `os_event_timer_reschedule_v1`，要求在相同抢占保护下确认所有者、标记及待派发状态才替换单调纳秒截止时间。可改已到期但未派发项，过去时间按当前读数计；同一截止时间按最初登记顺序，不按改期顺序。
- 不换令牌、槽位或回调，不释放所有者，不重新排队已派发项。事件来源不吞到期电平，不改变 park 的 PIT 截止，不在改期时唤醒线程。无 IRQ、用户 ABI、默认注册或构建选项变化。原有撤销与读取的结果码保持不变。
- 查找首空槽仅需在 n 个待发项的前 n+1 槽中查找；n=32 直接拒绝。运行项独占另一槽，不算待发。原工具链 UEFI 两对象节合计 15,226 B，初版候选 15,821 B；限制查找范围并共享匹配逻辑后为 14,848 B（含 BSS、未计链接对齐）。只比较指定工具和配置。

## 构建与检查

Clang/LLD 19.1.7、Rust 1.85.1、GCC 14.2、NASM 2.16.03、xorriso 1.5.6。用固定缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，每次经 make tools 校验。六组 all/check/iso/usb 均通过（每组 test-surface、boot-map、tty、console、shell 和 23 项 Python）。父版和候选默认均从独立干净检出重建；四组可选配置在提交前用同一候选树依次切换，核对补丁 SHA256 `cfeda5affaae808e7536886621e8adf17248d89eceab90b68dcf368edcfa7b57`，不是四次干净重建。BIOS 上限 1,031,680 B，默认功能不裁剪。

| 配置 | 普通 PE / B | Live PE / B | 余量 / B |
|---|---:|---:|---:|
| 原始默认 | 477,696 | 1,020,416 | 11,264 |
| 候选默认 | 477,184 | 1,019,904 | 11,776 |
| RAMFS_PAGES=1 RAMFS_TIMES=1 | 482,816 | 1,030,656 | 1,024 |
| EXT4_DIR_DIAG=1 LIVE_RESOURCES=1 EXT4_RSC_CHECK=1 | 477,184 | 1,030,144 | 1,536 |
| MEM_PRESSURE_EVENTS=1 | 479,232 | 1,024,000 | 7,680 |
| EVENT_SETS=0 | 459,264 | 984,064 | 47,616 |

默认 ISO SHA256 `fabaee0ba7ff8ce64bd40f74047a3e815a07c3a7b003e5236df24cc50aa5a147`，USB `5ca36fe5fade3894ed33fd281cb103a8a2786a0c3c2c0fb776f87d34783dc843`。文档本地链接、标题、勾选项、代码围栏和旧函数声明核对通过。文档检查初始命令的 shell 异常分支括号有语法错误，检查尚未运行；单独重发并在提交后复查均通过。

## 宿主实测

- 直接链接未改写的 timer、event_set、clock、sched_policy Rust 宿主对象，原版头文件编译的独立旧客户与新客户同进程测试。C 侧启用 ASan/UBSan，未对 Rust 插桩。用受控计数器和调度器替身模拟挂起与仲裁；默认来源、裁剪其他来源、增加压力来源三种配置各运行同一套 262,144 步模型，提交后重做。每次 71,230 登记、51,343 改期（22,907 次原已到期）、22,899 撤回、48,300 派发，余 31 再撤回，2,768 次满表拒绝。每一步核对待发数、回调顺序和身份，不以重复次数冒充不同样本。
- 另测 4×8 定时来源反序改为同一期限、8 完成 FIFO 和 32 定时槽同时满、未读/已读、错误来源或所有者、已取消或关闭、同槽复用、嵌套保护、运行中拒改和补满。等到派发取走待发项、尚未回调的间隙分别尝试改期、移除重绑、关闭重开；旧通知不落到新来源。6 组 park 脚本覆盖提前、推迟、取消、关闭、期限打平及重查。压力与 worker 来源不可改期。4,000,000,000/1 模型时钟的不可表示期限和 UINT64_MAX 均遭拒，原 8/12 tick 仍按时派发。未遍历 64 位令牌耗尽。
- 辅证：仓外复制原始与候选 timer.rs 各一份，仅末尾附受保护的只读槽位观测函数。对照未附探针的各自宿主对象，arm 函数节内容相同。2,612 组空洞掩码，覆盖全部单洞、双洞、单项存活、奇偶和随机稀疏状态；各 41,544 次登记尝试、36,884 次成功、2,048 次回调内补满。每次按从 0 扫描的首空模型核对令牌、位置、所有者、截止、已签发、运行和待发计数。原始与候选 82,525 个逐状态快照流 SHA256 同为 `e41d77740736dddab7237a743bbc916b811a6d65cc104c7e8136706ae8e92a23`（地址归一化）。额外 73,768 次改期、193,177 个快照通过。附探针结果不冒充原始对象实测。

## 双固件只读 Live：4/4（非 make smoke）

2026-12-24 14:27:05–14:27:39 UTC，在同一独占窗口顺次启动，未补跑。Q35 TCG，1 vCPU，256 MiB，无网络或真盘。只读 ISO 加 2 MiB 合成只读 Virtio 盘，UEFI 用私有变量副本。原样默认 ISO 与仓外调用者 ISO 各自双固件实测，不将后者计为原样启动。调用者只向 main.c 提前包含头文件，复用真实服务泵；78 个通用对象除 main.c 外均相同，Live storage/install 对象也逐字节相同。外置 Live 大小 1,027,072 B，SHA256（ISO）`497dad9f8995bb1a07ea50bd6eaa9897e83eb18256adb4b341bb54ad5d655230`。

| 配置 | TTY1 两次 ticks | ps 回收数 | 光驱读取 / B |
|---|---:|---:|---:|
| 原样 SeaBIOS | 33 → 278 | 0 | 1,046,528 |
| 原样 OVMF | 35 → 276 | 0 | 1,181,696 |
| 外置 SeaBIOS | 60 → 311 | 1 | 1,054,720 |
| 外置 OVMF | 63 → 311 | 1 | 1,181,696 |

- 每次真实 TTY1 输入 ticks、tty、Ctrl+C 取消；PS/2 Alt+F2 至 TTY2，串口 hostname、PS/2 echo timer，串口 Ctrl+] 1 回到 TTY1，检查 ps 和再次 ticks。每机 22 次 QMP send-key，核对串口逐字回显、命令结果和提示符。各一帧 PNG 本地目检：VBE 1024×768、GOP 1280×800，均见 Interrupted、console/idle、对应回收数及后续 ticks 和提示符。实帧不入本批文本。
- 均报告 xAPIC/IOAPIC、PIT 1,193,182/11,932，`VIRTIO-BLK: FAIL read-only disk`、`MODULE unavailable id=6 status=-7`、回退 RAMFS。QMP 前后两盘均写入字节、写操作、flush 计数为 0，介质 SHA256 未变。合成盘读计数也是 0；这不是块设备读写验收。未启动 USB、安装盘或其他可选配置，未测重启、KVM、真机或极限响应。
- 仓外探针在真实服务线程填满 8 来源与 32 待发槽。回调内检查运行中拒改、拒撤且可补至 32 个待发；到期事件不吞，取后旧标记失效。两项反序改至同一未来截止，按初次登记顺序回调。协作工作线程三次挂起，改期前后均仍阻塞，随后分别由服务泵发布、显式取消、原 PIT 截止唤醒，返回 0、10、8；前两次在各自同一 PIT tick 内返回（不意味着零延迟），第三次经 16 tick。join 后无待发或运行项，仅余 console 和 idle。
- COM2 关键段依次为 `TIMER PASS 0 181 3 4 6 33 3 0 0 10 0 8 16`、`TIMER PASS 0 181 3 4 8 35 3 0 0 10 0 8 16`。字段依次为失败行（0 为无失败）、断言数、直接回调数、服务步骤、起止 tick、线程 ID、三组返回值及所经 tick。派发已胜尚未发布的窄窗口仅由宿主受控交错覆盖。

## 复核命令

```text
nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 tools
nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 <表中配置或留空> all check iso usb
nice -n19 bash ../tests/host.sh frozen_host
nice -n19 bash ../tests/holes.sh frozen_slots
nice -n19 make --no-print-directory -j1 -f Makefile -f ../tests/probe.mk VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 tools all iso
nice -n19 bash ../tests/live-env.sh check
TIMER_WINDOW=approved nice -n19 bash tests/live-env.sh run
```

上述 tests 为本批仓外夹具，不是主仓路径。仅提交文字和关键段；关联全量日志、外置程序和帧的 SHA256 见 timer-sha256.tsv。日志名称用相对标识，不包含环境路径。
