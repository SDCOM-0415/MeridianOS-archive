# 阶段 3A-1：单核 xAPIC / I/O APIC 路由

- 日期：2026-12-22 UTC。主仓 `c361eeac3591876d651fa8010872289c94e2ef70`；实际集成测试树 `842c6bcbf4e90d448a68873e28be4f9b43b366e6` 包含 DMA 和 VM，和最终树仅有 bringup.md 中 UEFI ResetSystem 的文档表述差异，系统源码与构建规则完全相同；工具固定 SHA `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。
- Debian 13 x86-64 云容器，QEMU 10.0.13 TCG，OVMF 4M 和 SeaBIOS 1.16.3，Clang/LLD 19.1.7、Rust 1.85.1。
- 集成树干净构建通过：`make --jobserver-style=pipe -j3 all check iso`，`make smoke-uefi` 与 `make smoke-bios` 通过；两链启动日志均显示 PIT 经 I/O APIC GSI 2，双 PIC 已屏蔽；PS/2、PIT 调度、TTY、Virtio 读写恢复及复位均通过。普通 smoke 的实际截图为 `uefi.png`、`bios.png`。
- 宿主 ASan/UBSan：131 项 ACPI 固件表边界和 69 项中断控制器模型检查通过，含空缺、重复、校验与长度、x2APIC 拒绝、设置和回滚、屏蔽失败安全停机。宿主模型不等同于硬件验证。
- 独立 APIC 源码提交 `32801d668be5b70740ccf7528d8bf8e6a6a4d77a` 的验收与夹具另列在压缩包内。两个 `*-shared-irq.png` 来自独立探针镜像，显示 QEMU COM3 回环共享 IRQ4，并非把正式串口改成中断模式。
- 这只是兼容单核 PC 的固定 ISA 路由增量，其他拓扑仍可能回退 PIC 或安全停机。未实现 MSI/MSI-X、动态向量、x2APIC、SMP 或非 PC 中断控制器。没有真机与 KVM 验收，不关闭 3A-1。
- 合并版 Q35 的 QMP 独立复核显示两 PIC 掩码均为 ff，活动 pin 1→向量 33（PS/2）和 pin 2→向量 32（PIT）；OVMF/SeaBIOS 均通过键盘、串口、调度、重启与关机。独立 APIC 提交另通过双固件 i440FX、无 PS/2 以及异常或不支持配置下的 PIC 回退。
