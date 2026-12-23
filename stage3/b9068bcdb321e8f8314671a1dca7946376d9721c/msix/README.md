# 3A-1：QEMU 空根端口的一条 MSI-X 消息
主仓 `b9068bcdb321e8f8314671a1dca7946376d9721c` 的完整树 `307848c26f60524065bb031bf6dbbeb3996d3718` 与独立测试源码一致。本目录提供主要实屏 PNG，`evidence.tar.xz` 保留文本日志、跟踪和复测脚本。

**2026-12-23，双固件通过，限指定模型。** 测试源为干净检出的本地提交 `73add6a9e5d1bffbeb9ebcafe5fc6a5e5767ce32`，树 `307848c26f60524065bb031bf6dbbeb3996d3718`。父提交 `b235e5614d000133de75b6a91fa43a7926774090`，树 `6f3d0f172c11988d3daef73b097a6fa70f31c72a`。这是该增量的独立测试对象，合入其他增量后以合入记录为准。

环境：[版本与固件哈希](environment.log)。本地 x86-64 Debian 13 容器，QEMU 10.0.13，Q35 单核 TCG，无 KVM；SeaBIOS VBE 1024×768、OVMF GOP 1280×800。仅用一次性测试盘或 Live ISO，无真实磁盘、直通、网络、下游热插拔或迁移。构建工具固定为存档仓 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`；每个正式配置使用独立的新构建目录，预置的是逐文件校验的脚本和测试，不复用编译产物。

## 判据与结果

- [正式 RP 矩阵](matrix.log)：每种固件 13 个场景。正常 3 次、连续 32 次、无 PS/2 3 次、Live ISO 3 次，各 41 次；另有[与 EDU 交替](both.log)各 3 次。**正式源码共 88 次真正的 QEMU 模型 MSI-X 投递**，另有 6 次 EDU MSI，由两个模块串行复用同一消息项。该数字不含原型、宿主模拟、故障镜像和重跑。
- 每次从原生 QEMU 跟踪核对 43 个有序事件：[示例](bios-rp-delivery.json)。功能屏蔽下触发 Slot Command Completed，确认 PBA 为 1；两次单独 W1C 应答、转交表项屏蔽后仍待决。最后解屏蔽，必须见 APIC 消息写入、目标向量送达、目标 ISR 位、PBA 清零、处理程序重新屏蔽、EOI、停用与还原。通常向量 65；无 PS/2 时为 64。并非仅凭 Shell 输出或能力链推断。
- QMP 独立读取各 PCI 功能配置（常规 256 字节，PCIe 4096 字节）、BAR0 表项与 PBA；首次和末次释放均与初始配置相同。SeaBIOS 初始 Command 为 `0x103`，OVMF 为 `0x7`。按访客 CR3 遍历页表，核验唯一根端口 BAR0 页为 4 KiB、内核专用、不可缓存；跟踪只访问表项 [0,16) 和只读 PBA [0x800,0x808)。保留的是 BAR 窗口，正常释放的是消息向量。
- 缺设备、错 BDF、错端口、错插槽、有电源控制器、有下游设备、PIC 回退、无可用 ECAM、IOMMU 各 3 次 × 两固件；再加[默认关闭](disabled.log)各 3 次，共 **60 次拒绝或命令不存在**。未映射根端口 BAR，命令跟踪无配置写、MSI-X 表写和消息投递。调度、原有 IRQ 路由、一次性 Virtio 往返还原或 Live 帮助语言切换、关机均正常。
- [独立故障镜像](fixture.log)：仅在独立导出副本注入。首次跳过地址写，复核回退后同次启动可重试。两固件各 3 次，共 **另 6 次** MSI-X；在实际 IRR 与 ISR 状态提前申请释放均被拒。第四次已触发请求只抑制最后一次解屏蔽；QMP 读回表项与 PBA 为 `[0xfee00000,0,0x4041,1,1,0]`，配置仅改变 Command（关闭总线主控，禁用 INTx）与 MSI-X Enable/Function Mask。原目的地、待决消息及向量保留，重试被拒，不假造中断。注入逻辑不在正式源码。
- 默认、仅 RP、RP+EDU 三份 `all check iso` 均通过；默认与仅 RP 各两种固件的 smoke 都通过，含独立的预期 #UD。见[产物哈希复核](hash-check.log)。[同目录切换](switch-summary.log)依次为仅 RP、默认、仅 RP 且无 AHCI、无 Shell 工具、默认。五轮均核验链接符号和四种产物的命令存在性，旧模块未混入默认镜像。两轮默认的 EFI、Live EFI、BIOS 哈希分别相同，ISO 哈希不同，未验证 ISO 位级复现。
- [宿主模拟](rp-host.log)使用生产驱动、真实 Rust IRQ 与窗口登记表，模拟配置空间、APIC 和设备寄存器。普通构建与 C ASan/UBSan 各 10 万轮，均覆盖 51 个拒绝样例、两种初态各 6 处准备写失败回滚、20 种保留向量的故障及冗余屏蔽写丢失。另有 22 个 ACPI 策略场景和既有窗口、桥、DMA、Virtio、AHCI 回归。未给 Rust 加消毒器，关闭 LeakSanitizer。宿主轮次不计为 QEMU 投递。
- [离线重放](audit.log)复核 32 次测试启动、4 组 smoke 和全部 88 张原始画面（含调试与失败记录）。这不是通用 MSI-X、多向量、热插拔、动态卸载、SMP、真机、KVM 或 IOMMU 隔离验收，不关闭 3A-1。

实际画面：[SeaBIOS](bios-rp-screen.png) · [OVMF](uefi-rp-screen.png) · [无 PS/2](bios-no-ps2-screen.png) · [PIC 回退](bios-pic-screen.png) · [独立故障版保留向量](uefi-fixture-retained.png)。

## 复核与复跑

[完整记录](evidence.tar.xz)包含脚本、原始测试日志、跟踪、QMP 快照、产物哈希及无损截图，不附编译缓存和磁盘镜像。移除宿主绝对路径、临时目录名和 QEMU 的宿主内存对象指针，保留访客地址、事件顺序、数值与全部失败结果。解包后可在不启动 QEMU 的情况下复核：

```sh
sha256sum -c SHA256SUMS
mkdir replay
tar xzf evidence.tar.xz -C replay
python3 -B replay/audit.py
python3 -B replay/recheck-first.py
```

从匹配源码的干净检出根目录复跑；准备 Make、Clang/LLD、NASM、Rust、xorriso、QEMU、OVMF、Python 3 与 Pillow。令 E 指向解包目录，O 指向新目录。使用默认网络获取固定版本工具，或给 candidate-build.sh 的第二个参数传已校验的工具快照目录。仅供隔离实验机，具体 QEMU 参数见 matrix.py。

```sh
O=$(mktemp -d)
bash "$E/candidate-build.sh" "$O/final"
bash "$E/rp-host.sh"
bash "$E/rp-policy.sh"
sh "$E/io-host/check-io.sh"
sh "$E/io-host/host.sh"
bash "$E/run-matrix.sh" "$O/final"
python3 -B "$E/matrix.py" build/default "$O/final/disabled" bios:disabled uefi:disabled
python3 -B "$E/matrix.py" build/both "$O/final/both" bios:both uefi:both
bash "$E/fixture-build.sh" "$O/instrumented"
python3 -B "$E/matrix.py" "$O/instrumented/build" "$O/final/fixture" bios:fixture uefi:fixture
RP_MSIX=0 EDU_MSI=0 bash "$E/collect-smoke.sh" "$O/final/smoke-default" build/default
RP_MSIX=1 EDU_MSI=0 bash "$E/collect-smoke.sh" "$O/final/smoke-rp" build/rp
bash "$E/config-transition.sh"
```

## 失败记录

1. 首次基线探测早于 BIOS 镜像生成，见 `baseline.log`；构建结束后双固件重跑见 `baseline-02.log`。原型及差异放在 `dev-01/`、`dev-01.patch`，不作正式结果。
2. 预备矩阵在三项通过后环境中断，保留 `matrix-01/` 与 `matrix-interrupt.log`，从未完成场景续跑见 `matrix-02/`；正式矩阵另从干净源码完整执行。
3. 第一轮双固件故障版被旧解析器误判为 176 而非 175 个事件：最后保留屏蔽状态后，旧解析器把普通时钟 EOI 记作消息 EOI。原始 `fixture.log`、`fixture/`、`trace_check-01.py` 都保留。新判据要求目标 APIC 投递且目标 ISR 位置位。对原始数据[重新解析](recheck-first.log)后与相同故障镜像重跑的 175 个事件完全一致。正式矩阵也用新判据重新复核。
4. 首次离线复核误以为无 PS/2 的提示与 PIT 在同一行，见 `audit-01.log` 和 `audit-01.py`；按实际的两行日志分别核对，并排除 PS/2=64，完整复核通过。上述解析修正均未改正式源码。
