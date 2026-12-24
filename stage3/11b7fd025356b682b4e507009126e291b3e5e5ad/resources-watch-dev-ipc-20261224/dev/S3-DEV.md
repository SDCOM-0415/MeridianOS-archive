# S3-DEV：两种可选消息中断的预检撤销与向量复用

2026-12-24 UTC，x86-64 Linux 本地容器。这是独立候选树的增量结果，不代替合并后的验证，也不关闭整个 S3-DEV 或阶段 3A。

- 对照：11b7fd025356b682b4e507009126e291b3e5e5ad
- 生命周期：9ad10f895fdb2d8617ccc55614de30cecaf8d99c
- 最终验证：f4e0422688be916d367141b621d111ee0914638e（树 c2998aa728c5cda068a57398b2b1d2720df04507）
- 固定工具：f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da（按 Makefile 校验的 GitHub Raw 缓存）。

## 结果与复核方法

只对已有的单核 Q35 TCG EDU MSI 与空根端口 MSI-X 有效。向量已登记、来源已关闭且尚未对设备编程时，预检不通过就凭原所有者和令牌尝试释放。仅确认成功才清令牌；回收不明或通知已发出而结果不明时继续保留。常驻 BAR 并未解除。没有新增公共头文件、第三方驱动、真实硬件或通用热插拔验收。

宿主用 GCC 14.2.0 C17 -O2、ASan/UBSan（不含 LSan）、Rust 1.85.1；实际驱动入口与 IRQ 注册表，HAL/寄存器为内存模型。用链接时包装 os_irq_query_v1 模拟一次查询未就绪。初轮 RP 试具在通知后结果不明时误要求恢复原命令字，断言失败；按原先保留规则改为检查暂停和屏蔽，未因该断言改写产品。复测含计数上界、空池、占用、初始命令被拒、发出后不确定、错误令牌/所有者、重试与全部 65,536 个 16 位池掩码。每个模块 66,628 个周期，检查计数不代表访客操作次数。

    11b7fd0 / EDU、RP: transient-query-refusal: writes=0 releases=0 owner=1 retry=HELD
    f4e0422 / EDU、RP: transient-query-refusal: writes=0 releases=1 owner=0 retry=DELIVERED vector=64 released=yes
    EDU checks=66628 valid=33122 refused=33122 retained=384
    RP checks=66628 valid=33122 refused=33122 retained=384
    profile cases=165 accepted=96 rejected=69 fixed-check-reads=2295

签名校验移至同一 x86 私有函数。合成的 165 组设备签名及 BAR 入口对比父版本，接受、拒绝和读取顺序一致。

构建用 Clang/LLD 19.1.7、Rust 1.85.1，逐个干净 worktree 执行 make -j1 VERSION=dev [下表独立选项] tools，再以相同选项执行 make -j1 VERSION=dev [选项] all check iso usb。各配置均跑五个宿主程序和 23 项 Python；这里的 Python QEMU 测试不是实际启动。

| 树 | 配置 | Live 字节 | 距 1,031,680 B 上限 | 结果 |
|---|---|---:|---:|---|
| 11b7fd0 | RP_MSIX=1 | 1,034,240 | −2,560 | 原基线超限 |
| 9ad10f8 | RP_MSIX=1 | 1,034,752 | −3,072 | 超限 |
| 9ad10f8 | EDU_MSI=1 | 1,030,144 | 1,536 | 通过 |
| f4e0422 | 默认 | 1,020,928 | 10,752 | 通过 |
| f4e0422 | EDU_MSI=1 | 1,030,144 | 1,536 | 通过 |
| f4e0422 | RP_MSIX=1 | 1,031,168 | 512 | 通过 |

两次超限均报 “PE exceeds the BIOS payload limit (1031680 bytes)”。试算仅对 RP 对象追加 -Oz 仍超 512 B；保留 -Oz 并复用原有签名检查后，未裁剪默认功能、未提高上限。最终三配置的 ISO 直接 PE、El Torito ESP、USB FAT、BIOS CD 和 BIOS USB 载荷均吻合各自 Live PE，每个 FAT 用 fsck.fat -n 检查。没有验证两种选项同时开启。

默认配置与 f93781b30445c609c0c19268be6288d7e54acfdb（至 11b7fd0 仅变 AGENTS.md）同工具链既有对照的普通、Live PE 节布局与 .text 完全一致。整份普通 PE 的 8 个差异字节仅在 CodeView 标识内，Live 的 20 个差异字节仅在两个该标识和内嵌 PE 的 cksum，不声称整份二进制一致。

编译参数检查首轮误对两份 .S 汇编要求 -O2。改为只对 C 源检查后通过：三个配置中只有 RP 开启时的 rp_msix.c 追加 -Oz；调整的是检查脚本，未改变产品。

## 实际访客验证

同一容器使用 QEMU 10、q35,accel=tcg、-m 256M -smp 1 -nic none -display none，独占串行运行；禁用 KVM，不接物理设备。按 docs/bringup.md 分别加：

    -device edu,bus=pcie.0,addr=5
    -device pcie-root-port,bus=pcie.0,addr=6,id=notice,port=86,chassis=77,slot=93,power_controller_present=off

每次均从对应选项的只读 ISO 冷启动，新建独立只读 2 MiB 合成盘；OVMF 变量使用临时副本。各运行 hostname、pci tree、4 次 edu irq 或 rp irq、pci tree、hostname。第 3 次用 QMP 模拟 PS/2 键，其他经 COM1。每次计数恰增 1，连续复用同一向量；命令前后均有该功能专用 BAR0 一页。QMP 确认两份介质只读且 SHA-256、读写统计在命令前后不变，原生 PNG 经内置字形逐行核验。下表写入和 flush 均为 ISO 与合成盘合计操作数，不含临时固件变量。

| 模块 / 固件 | 向量 | delivered | 写入 / flush | BAR0 范围 |
|---|---:|---:|---:|---|
| edu / bios | 65 | 1→4 | 0 / 0 | MMIO=[0xfea00000,0xfea01000) |
| edu / uefi | 65 | 1→4 | 0 / 0 | MMIO=[0x81000000,0x81001000) |
| rp / bios | 65 | 1→4 | 0 / 0 | MMIO=[0xfea11000,0xfea12000) |
| rp / uefi | 65 | 1→4 | 0 / 0 | MMIO=[0x81211000,0x81212000) |

    EDU 00:05.0 MSI vector=65 delivered=4 acknowledged; released

    RP 00:06.0 MSI-X vector=65 PBA=1->0 delivered=4 restored; released

访客覆盖正常投递和安全复用；首次查询失败与保留分支仅在宿主模型验证。由测试程序终止模拟器，不作为正常关机、重启或默认镜像启动验收；未在本增量运行完整 stock smoke、USB 启动、真机或 S3-DEV 整体验收。本轮不新增公开图片；仅列本地原始 PNG 和完整原始记录的 SHA-256 与结论，见 [S3-DEV-checks.tsv](S3-DEV-checks.tsv)。
