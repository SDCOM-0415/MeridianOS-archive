# 阶段 3A-2：用户缓冲区复制，D-026 文档更新后复验

- 主仓候选 `3e5d878fd697b93f4cce6dd359b8d0cf58c04a3a`、受测本地提交 `a850a2d8eb3f1f90ec3598c33f34e42f8b0651ce`，相同树 `fe03f2385892e383748b0c7efa40f7b49bde8728`。主线父提交 `1f6fc0c08052bac6ae26ef40b1a00b264ef97066` 的 D-026 和路线图全部保留。
- 初次独立测试树 `bd80fd5a00d1f6dcc4280360a815487e9739467b`（本地 `ccb823af87c2c5fc6768745fced760d84aea24b0`）与最终树仅六份 Markdown 不同。原始 [64 轮宿主与双固件完整证据](https://github.com/SDCOM-0415/MeridianOS-archive/tree/c289407654f5fee1f8b3c79979ba21ae080ff452/stage3/33bd4f3fe34460af9345ca75be5490b19320041c/user-copy)保留；主线保护拒绝推进已过时父提交，没有重写主线。

2026-12-23 Linux 容器、Rust 1.85.1、Clang/LLD 19.1.7、QEMU TCG。新树复跑 `make --jobserver-style=pipe -j2 BUILD=build/run EARLY_RUN=1 all check iso live-usb`，固定存档工具 SHA 切到已验真的本地缓存；随后顺序实测 BIOS / UEFI，各两个互不共享的 CPL3 根和跨页往返，TTY、sched 和关机正常。命令、实际帧、串口和 QMP 日志见 `retake.tar.xz`。默认仍关闭早期执行；只为内核内部处理最多 256 字节的用户缓冲区，不建立正式 syscall ABI、允许任意 ELF 或开放用户 IPC。
