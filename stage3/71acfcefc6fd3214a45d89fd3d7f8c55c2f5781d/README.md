# 3A-1：内核线程持锁归属与退出防护

2026-12-23（UTC+8）。主仓 `71acfcefc6fd3214a45d89fd3d7f8c55c2f5781d` 和独立干净受测提交 `e4544068e414593c9b55ef8e9ae7c730513afad5` 的完整树均为 `6a300c7bf46136c2c05680fd9bd81b5ea31d0f93`。

- 默认干净构建、双固件 smoke、四组 Live ISO/USB 冷启动通过。SeaBIOS/OVMF 在单核 QEMU TCG 下验证，无 KVM。源码没有测试开关或探针。
- 宿主覆盖 256 种混合队列排列、10 万次有序交接；第九把锁拒绝不入队，持其他锁的条件等待拒绝不改原锁或排队者。条件超时、取消和交接仍遵守重获锁语义。
- 一次性探针在 BIOS/APIC、UEFI/APIC、BIOS/PIC 各回收 750 个线程并观察到真实 PIT 抢占。双固件各两例（显式退出、线程入口返回）持锁时都在发布退出、唤醒 joiner 之前诊断安全停机；不静默解锁，QMP 双样本确认 HLT=1、IF=0。
- 专项 PNG 为实际 QEMU 实屏；压缩包内独立说明和日志明确区分产品与探针。范围为可信单核内核线程，不提供失主恢复、优先级继承、SMP 或用户态同步，不关闭整阶段。

[BIOS 交接](bios-ledger.png) · [UEFI 交接](uefi-ledger.png) · [BIOS PIC 交接](bios-pic-ledger.png) · [BIOS 显式停机](bios-explicit-halt.png) · [UEFI 隐式停机](uefi-implicit-halt.png) · [日志与复测脚本](evidence.tar.xz)
