# 3A-1：条件变量与超时、取消后的锁重获

2026-12-23（UTC+8）。主仓 `3b4ffe2e8c2ea80255e41e2bbf7f178fe31d247f` 与本地干净受测提交 `40d14e9f39f151ac96b99250fa09f1e68319fe26` 的完整树均为 `6f3d0f172c11988d3daef73b097a6fa70f31c72a`。Linux x86-64 容器，QEMU q35 TCG、单核、SeaBIOS 与 OVMF，无 KVM。

- 干净 `make all check iso live-usb`、双固件 smoke、两固件的 ISO/USB 四次启动通过。
- 条件变量绑定互斥锁，预留重获位置，测试排队通知不丢、过期队首不吞唤醒、取消与超时后持锁返回、队列满和 IRQ 拒绝。SeaBIOS/OVMF APIC 与 SeaBIOS PIC 三组 QEMU 实测，每组 160 轮交接及 8,192 次有序状态更新；真实 PIT 抢占正常，线程回收后无页数漂移。
- 宿主模型覆盖 256 种队列排列及 100,000 次交接，预期负控确实被断言拒绝；首轮外部脚本对首个断言假定过窄，修正前后均保留。独立测试镜像只用于专项，不进产品源码。
- 只限 BSP 内核，不支持优先级继承、弃锁恢复或用户态。超时、取消并不限制等待重新拿到锁的时长。不将整个 S3-SCHED-2 或 3A-1 标为完成。

[SeaBIOS APIC](bios-condition.png) · [OVMF APIC](uefi-condition.png) · [SeaBIOS PIC](bios-pic-condition.png) · [日志与复测](evidence.tar.xz)
