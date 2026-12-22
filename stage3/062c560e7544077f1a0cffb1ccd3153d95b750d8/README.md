# 3A-1 首批集成验收：上下文、时钟与 PCI 枚举

- 日期：2026-12-23（UTC+08）；主仓 `062c560e7544077f1a0cffb1ccd3153d95b750d8`，树 `c5fc1bf4a47cec425b4c7fc3780739c6783704b4` 与实测本地树逐 SHA 核对相同。本批以已推送的 `d076d331390ca3014e582ff16b3874e522333b2e` 为父；更早的物理页测试另见同级对应目录。
- 环境：自有 Debian 13 x86-64 容器，QEMU 10.0.13 q35 单核 TCG（无 /dev/kvm），OVMF/GOP 1280×800 与 SeaBIOS/VBE 1024×768；隔离测试盘，未挂宿主磁盘。Clang/LLD 19.1.7、NASM 2.16.03、Rust 1.85.1、工具锁定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。
- 集成源码从空构建目录执行 `make BUILD=/tmp/meridian-3a -j5 all check iso`（实测构建目录名不同），既有宿主测试、23 个 Python 用例和双启动项 ISO 目录验证通过；`make BUILD=/tmp/meridian-3a smoke` 双固件均通过，含复位、TTY/PS2/串口、virtio 隔离测试盘往返、独立异常演示。
- ISO 冷启专项：首轮 4608 MiB、默认光驱枚举的 OVMF 在 60 秒内没有进入内核，保留串口/QMP/错误记录。用明确的 IDE 光驱 bootindex 和 180 秒等待上限复测，两种固件都从 ISO 到 Shell，输入 `mem`，均打印高页自测通过（655360 页）；不能仅据复测判断首轮超时根因。截图 `*-iso.png` 与串口 `*-iso-com1.log` 来自这次集成复测。集成相关命令、截图对应参数、构建和双链日志在 `integration-evidence.tar.gz`。
- x87/SSE2 独立局部测试：QEMU 双固件每条 8 个干净线程、1024 次恢复、IRQ 中主动污染 x87/XMM/MXCSR 后状态恢复；宿主 65536 次往返与三种故障负控。屏蔽 SSE2 的 Legacy 安全停止。完整局部测试 SHA、与集成的区别、失败与重跑均见 `context-evidence.tar.gz`。
- 时钟独立局部测试：宿主验证分频换算、饱和、错误路径、回拨和日历；模拟 RTC无效/忙样本；双固件实际跑 `date` / `date rtc` / `uptime`，检查闰日、键盘与串口及语言。无 Shell 工具的裁剪构建通过。完整记录见 `clock-evidence.tar.gz`。
- PCI 独立局部测试：ASan/UBSan Mock 覆盖零设备、多功能、上限、全域与身份变化；QEMU 双固件有 PCIe 桥的 3 条总线、9 个功能，QMP 结果与 Shell 一致，两个独立临时盘字节不变。完整命令及原始枚举见 `pci-evidence.tar.gz`。
- 评审：内核关联接口/主机参数的边界检查见源码；更新 roadmap/decisions/design/bringup，README 无新增使用前提。本批不关闭任何完整里程碑，不宣称抢占、用户态、APIC/MSI、IOMMU、全平台时钟、真机或 KVM。未手动运行日常 CI，不打 tag、不发版。
