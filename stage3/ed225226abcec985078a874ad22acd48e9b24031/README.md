# 阶段 3A-1：单核 PIC 中断归属与延后处理

- 日期：2026-12-22 UTC。主仓 `ed225226abcec985078a874ad22acd48e9b24031`；验收检出的本地 Git 树与该提交精确一致：`de23dfcc6e57022bd1185fb68329a19c0054c7f7`。运行脚本固定在 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。
- 环境：Debian 13 x86-64 云容器，QEMU 10.0.13 q35/TCG（无 KVM），OVMF 4M、SeaBIOS 1.16.3，Clang/LLD 19.1.7，Rust 1.85.1，NASM 2.16.03。
- 干净检出通过 `make --jobserver-style=pipe -j3 all check iso`，两个 `make smoke-uefi`、`make smoke-bios` 均通过；截图 `uefi.png`、`bios.png` 来自本次集成测试。ISO 只验证了构建，未单独冷启动。
- 专项：宿主 C ASan/UBSan 与 Rust IRQ 检查覆盖边界、独占/共享、令牌、重复回收、延后合并、屏蔽/级联、虚假中断和 100,000 次生命周期。独立探针构建在双固件实测 QEMU COM3 回环 IRQ4，两次收包合并成一次延后处理；两种固件也测试了无 PS/2 时的串口回退。探针不进入生产源码。
- 附包记录命令、失败尝试和结果。实现仍只覆盖单核 8259 PIC；APIC/MSI-X、IOMMU、通用 DMA、真机、KVM 均未验收。
