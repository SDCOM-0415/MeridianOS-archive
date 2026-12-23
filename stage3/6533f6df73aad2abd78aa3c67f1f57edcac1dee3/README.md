# 阶段 3A-1：PCI 父桥和内置驱动寄存器窗口归属

2026-12-23（UTC+8）。主仓 `6533f6df73aad2abd78aa3c67f1f57edcac1dee3` 与正式干净受测提交 `553cedb9fd8300074a844ddd6e2a173fc8a52b74` 的完整 Git tree 均为 `29f48535a74db2b96e7c861042762ddce8b0de21`。

- Debian 13 x86-64 云容器，QEMU 10.0.13 单核 TCG，无 KVM，SeaBIOS/OVMF，Clang/LLD 19.1.7、Rust 1.85.1。四配置干净构建与检查，三配置双固件 smoke，关闭 Shell 工具的定向测试均通过。Q35/i440FX 与两固件的两级桥拓扑、窗口和原 PCI 输出均经核对。
- 只登记内置 AHCI、传统 Virtio 和可选 EDU 实际获用的 PIO/MMIO 窗口；注册前验证细节、排除重叠。窗口发布后保留到重启，不代表热卸载、通用 BAR 探测、设备文件或硬件隔离。
- 双固件共六次安装并冷启动复核持久化；六次首盘读故障试验中，首盘不可选、健康盘仍可选，测试盘保持零写及摘要不变。宿主覆盖 16/17 个窗口、256/257 个功能边界和 30,000 次预留撤销。
- 原候选的中文帮助有 8 个字缺失。新树修改文案后，双固件简繁四张 QEMU 实际画面逐字逐像素符合内嵌字库。包内单列旧候选证据和开发期多盘测试脚本的四次超时，并保留修正重跑结果；不能用旧树测试替代新树。没有关闭 3A-1。

[Q35 拓扑](uefi-q35-tree.png) · [Legacy 简](bios-zh-CN.png) · [Legacy 繁](bios-zh-TW.png) · [UEFI 简](uefi-zh-CN.png) · [UEFI 繁](uefi-zh-TW.png) · [故障选盘](bios-eio.png) · [日志与复测](evidence.tar.xz)
