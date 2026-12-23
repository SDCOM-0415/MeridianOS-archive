# 阶段 3A-1：AHCI 接入 DMA v1

2026-12-22 UTC。主仓 `c574e24d7a74e12bf0fcfa0d1c808b91bc5d684e`，独立干净检出 `d6c837eeec810350e04a74f175fa3f35d6120c05`，两者完整 Git tree 均为 `01354eb0707459a7e1337703361163bfb2a30584`。

- Debian 13 x86-64 云容器、Clang/LLD 19.1.7、Rust 1.85.1；QEMU 10.0.13 Q35 TCG，OVMF 与 SeaBIOS。默认与 AHCI=0 均通过干净 all/check/iso/live-usb 和双固件 smoke。
- 两种固件各三次 Live 安装，分别覆盖 SATA DMA48、QEMU 模拟型号触发的 DMA28 单扇区，以及传统 Virtio；每次移除 ISO 后都独立冷启动两次，验证文件与语言保留。未验证真 VMware。
- 两个固件分别在双 SATA 和 SATA+Virtio 模式向一块临时 SATA 盘注入读取错误；可确认故障端口停止时，另一盘仍可选，未写入任一盘。若停机、地址或 PCI 身份无法确认，控制器拒绝新请求并保留已发布页，这一分支仅由宿主模型验证。没有硬件 IOMMU 隔离。
- 39 条 AHCI 宿主场景、既有 DMA 3 万轮与 Virtio 12 条场景通过。包内原始说明列出脚本、实际命令、成功结果和初版失败记录；直览 PNG 为真实 QEMU 画面。此增量不关闭 3A-1。

[Legacy SATA 冷启动](bios-sata.png) · [UEFI SATA 冷启动](uefi-sata.png) · [Legacy 混合盘错误](bios-eio.png) · [UEFI 混合盘错误](uefi-eio.png) · [日志与复测脚本](evidence.tar.xz)
