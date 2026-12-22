# 阶段 3A-1：单调截止时间与可取消单次定时器

日期：2026-12-22 UTC。主仓 `52a8d10ca9031c9c25594310faac09fbdd715cf8`；集成源码树 `44ca13f4a6fe0dfa2a9d750739676a0a00dc41e7`，含 PCI 能力枚举。独立受测定时器提交 `10f4d06453846d62937691e93c4d54c80c0c2872`，树 `942819a01df5308134bb71a50fcf02895d58196e`；集成时未改动定时器实现。工具固定在 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。

- 环境：Debian 13 x86-64 容器、QEMU 10.0.13 q35/TCG、单核、OVMF 与 SeaBIOS；Clang/LLD 19.1.7、Rust 1.85.1。
- 集成树干净构建、`make check`、ISO 构建及两条固件 smoke 均通过。单独受测树的 ISO、raw USB 在两种固件上也均冷启动通过。下方介质截图来自独立受测构建。专项截图来自集成树的临时探针镜像。
- 宿主通过 100 万个时间换算样本和 24 万步队列模型，覆盖满表、取消、截止和令牌耗尽。QEMU 专项验证双固件 APIC 和 SeaBIOS PIC 下的真实 PIT 抢占、撤回/派发、同步与终端回归；定时回调在服务上下文而非中断内运行。
- 解包后 `independent/README.md` 列出独立专项的完整复测命令与日志。没有合入测试专用探针，未验证真实硬件、KVM、多核或高精度/硬实时，不关闭 S3-TIME-2 或整个 3A-1。

[Legacy ISO](bios-iso.png) · [UEFI ISO](uefi-iso.png) · [Legacy 专项](bios-timer.png) · [UEFI 专项](uefi-timer.png) · [PIC 专项](bios-pic-timer.png)
