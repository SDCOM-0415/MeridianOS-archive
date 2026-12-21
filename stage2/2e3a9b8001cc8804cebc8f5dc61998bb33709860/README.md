# Legacy BIOS 大载荷暂存：ISO 构建与启动回归

- 日期：2026-12-21（UTC+08:00）。主仓 `2e3a9b8001cc8804cebc8f5dc61998bb33709860`，本地测试树 `e280cc00092bc20f20e041a8ccd1eac0fc05916a`。打包工具固定至存档 `80a5a843df46426e13a7119075e8f75073625dbd`，其逐文件 SHA-256 由 Makefile 核验。
- 环境：自有 Debian 13 x86-64 容器，LLVM 19.1.7 / Rust 1.85.1 / NASM，QEMU 10.0.13、q35、SeaBIOS 与 OVMF。实际加速器 TCG（无 KVM）；没有进入 Codespaces，未触发日常 CI、创建标签或发版。
- 旧提交 `d79dfca` 的 Legacy BIOS 打包只允许 458,752 字节（448 KiB）的 PE，原本从 0x10000 暂存至 0x80000。Live PE 同时包含启动内核和安装 payload，比普通 smoke 使用的 PE 大。用归档中的链接器包装给 Live PE 加一个有效、初始化的 96.5 KiB 节后，旧版确切重现 `PE does not fit the conventional-memory staging window`，未生成 ISO。该受控复现的 PE 为 553,472 字节；不能由此断言维护者 Codespace 上的精确大小。
- 新版 EDD 仍逐扇区读入 64 KiB 低端缓冲，分批搬到经 E820 核验的高端暂存区，再按 PE 节表装入 2 MiB 以上。光盘最后一个块向上取整并计入边界检查；USB 的 ESP LBA 2048 不移动，暂存/镜像目的区不得碰保留范围。PE 文件上限为 1,031,680 字节，超过会在生成镜像前拒绝。
- 默认与 553,472 字节的增大 Live PE 均生成 ISO。分别把同一份 ISO 作为唯一的启动盘，SeaBIOS 与 OVMF 均进入 Shell 并执行 `help`、`version`；图片来自实际 QEMU 显存。默认与增大 ISO 各自的 SHA-256 在构建日志包中。附原有双启动 smoke、USB 与安装后首次启动回归。单测共 17 项。
- KVM、VMware 与真机未由本批容器实测。没有归档 ISO 本体或工作缓存。

## 复跑

```sh
make -j4 all check iso live-usb
make smoke
make -j4 BUILD=build-large iso live-usb LLD_LINK=/path/to/archive/large-pe.sh
TOOLS="$(make -s BUILD=build-large tools-dir)"
T=/path/to/archive/test_media_boot.py
python3 "$T" --build build-large --tools "$TOOLS" --out /tmp/big-iso-bios --firmware bios --media iso --input serial --language en
python3 "$T" --build build-large --tools "$TOOLS" --out /tmp/big-iso-uefi --firmware uefi --media iso --input serial --language en
```

旧版复现：从干净的 `d79dfca` 检出执行 `make iso LLD_LINK=/path/to/archive/large-pe.sh`。归档脚本用于构造可控的大载荷，不属于系统构建。

另外，`limit-tests.tgz` 给同样代码构建出恰好 1,031,680 字节的 Live PE（2015 个 512 字节扇区，CD 最后一个 2048 字节块补 512 字节）。该 ISO 同样通过两种固件的 Shell 与命令验证；同载荷的 Live USB 通过 SeaBIOS。压线测试 ISO 的 SHA-256 为 `2e75a4e5cd8b4405fbd9f7a37affa8095f71c0b751b3d85dea16735d312b6f99`，帮助区别于常规 ISO，复跑方式见包内 `edge.sh`。
