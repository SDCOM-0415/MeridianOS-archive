# 阶段 3A-1：按线路分配中断向量
- 2026-12-22 UTC。主仓 `fca9befb89b168f1b4a2564ad77311f4b1a48f86`；带 Slab 的集成源码树 `9c018a13d96f1f424766d56fbb497ba143b1147c`。独立专项源码 `78d7c385fd57e6da47dc65cd57f09eacad431b84`，树 `a3b21dd47c60387a03c52497c8ea6a9a0444b10a`；本次合入没有修改这批技术变更。
- Debian 13 x86-64 云容器，QEMU 10.0.13 q35/TCG，OVMF 和 SeaBIOS，Clang/LLD 19.1.7、Rust 1.85.1。构建工具固定在归档提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。
- 集成树干净执行 `make --jobserver-style=pipe -j3 all check iso` 与双固件 smoke 均通过，包含调度、TTY、PS/2、PIT 与 Virtio 读写回归。APIC 走 PS/2=64、PIT=32；`bios.png`、`uefi.png` 是集成镜像实际截图。
- 独立测试还覆盖 q35/i440fx、多 CPU 固定 PIC 回退、无键盘，及动态池耗尽、寄存器改写拒绝、取消屏蔽失败时的固定向量回退。两固件的 QEMU COM3 专用探针均确认：向量 65 确实进入 LAPIC IRR 后，释放必须拒绝，另一 IRQ 只能拿 66；原注册者收到一次字节，完成处理后 65 才可复用。宿主 200,000 次登记/释放循环与边界检查通过。
- 日志包中的独立 README、测试脚本、宿主/串口/QMP 日志保留开发与仪器配置的失败记录。专项截图来自一次性测试镜像，未将探针加入主仓。
- 本批不实现 MSI/MSI-X、SMP、通用 PCI 动态路由或真机/KVM 验收；不关闭整个 3A-1。

[Legacy 待决画面](bios-pending.png) · [UEFI 待决画面](uefi-pending.png) · [Legacy 回收通过](bios-complete.png) · [UEFI 回收通过](uefi-complete.png)
