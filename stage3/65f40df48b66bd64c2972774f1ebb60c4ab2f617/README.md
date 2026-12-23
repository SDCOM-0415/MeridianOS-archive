# Meridian OS 3A：Live 只读 MBR / EBR 检查

精确发布父 `03bb8ea6fc1e4dee1e6f1651f308af01eb1055e2`，树 `949c6fbe60832494ecda3c32dec4873bf834cb4b`。本地候选 `cec50820e7880e6f3018252a03db4d8ccb7ea0da`，树 `695adbe50a2c3b1391b5a6761de098ff8f28c5a2`。不推送。证据来自 Dec 23–24 UTC+08 固定 Clang/LLD、Rust、NASM、单核 256 MiB Q35 的 SeaBIOS/OVMF TCG。未测试真机或 KVM。

## 能力与边界

- `MBR_CHAIN_DIAG=1` 仅在受信 BSP Live 启用；默认 0，需 SHELL_TOOLS，未插桩产品无新的 Shell 命令。显式选择现有可用的一个保护状态资料盘，以选择身份与代次匹配。旧 Virtio/AHCI 条件保持，AHCI 身份核对可能含 IDENTIFY（并非 LBA 读取）；不会开启新设备。64 MiB AHCI 反例与 guest-RO Virtio 反例都继续拒绝，不试图扩大支持。
- LBA 0 加至多 16 个 EBR，每次只读一个 512 字节的表扇区。不读分区内容，不挂载/写入/刷盘/修复，不建立稳定存储身份或持久句柄，不接启动/安装和其他执行路径。前后身份检查不是应对外部写入的原子快照。空首扇区或空表项不等于整盘可写或空盘。
- 宿主 ASan/UBSan 38 例及 null 输出覆盖。固定缓存四套 clean `all check iso usb`；正式父与默认普通 477696 B / Live 1020928 B，代码与布局逐字节相同，仅 CodeView ID 与嵌入普通 checksum 不同。启用 1024000 B，裁剪 891904 B，外置夹具 1024512 B。原 BIOS 限 1031680 B。20 个 ISO/USB 实际载荷检查通过。
- 每固件 11 专项启动（另保留第一次 BIOS 正例）：真实旧 Virtio 与 SATA AHCI 的合成 128 MiB 资料盘分别返回主、容器、逻辑 5/6，只消费所选盘三个分区表扇区，另一盘未读。实际晚 EBR EIO 两固件两总线均验证原块错误；循环、后继 EBR 被数据覆盖、保护混合表、超限、越界及空表均无部分输出。QMP 零写、零 flush；光盘与每块盘完整 SHA-256 前后一致。16 个未插桩父/默认/开启/裁剪 ISO、USB 启动与四个原版 smoke 独立记录；旧 smoke 特有的合成数据写后复原不计入零写。
- 首轮构建误把通配收集到的解析对象编进默认 EFI（默认一度 1026048 B）；日志与 map 归因在 first/，最终明确将对象从通配中排除，只在 opt-in Live 链接。未放宽任何 BIOS 限额。裁剪首次 TTY 夹具误期待已被裁剪的 hostname，原四次日志与帧在 first/live/；仅改外置验证为核心 echo，再复验同一官方裁剪镜像，产品树不动。未勾 S3-DISK-2 整项。
 
## 复验

1. 在精确候选、精确父各自干净 checkout，用固定 TOOLS_COMMIT 校验后的工具脚本。在互相独立的 BUILD 中执行 `make -j4 BUILD=... [MBR_CHAIN_DIAG=1|SHELL_TOOLS=0] all check` 和 `make -j3 BUILD=... [...] iso usb`，可用 scripts/verify-media.sh 与 scripts/compare-pe.py。默认与开启分别执行 `make BUILD=... QEMU_ACCEL=tcg [MBR_CHAIN_DIAG=1] smoke-bios` 和 `smoke-uefi`。
2. 在候选根使用 `cc -std=c17 -Wall -Wextra -Werror -g -fsanitize=address,undefined -Iinclude -Isrc/arch/x86_64 scripts/host.c src/arch/x86_64/mbr_chain.c -o /tmp/mbr-host`；`ASAN_OPTIONS=detect_leaks=0 /tmp/mbr-host`。
3. 仅在独立的同树测试 checkout 应用 scripts/fixture.py scripts/fixture.inc，再建 `make BUILD=... MBR_CHAIN_DIAG=1 all iso`。对 bios/uefi 依次运行 `python3 scripts/guest.py <夹具构建目录> <记录目录> <bios|uefi> <场景>`（good cycle covered hybrid eio-v eio-a bound outside emptytable cap64 virtio-ro）。实际 QEMU 从固定脚本制作的独立副本冷启；宿主不挂载资料盘；合成盘临时生成。用 `python3 scripts/live.py <记录目录> <固件> <未插桩构建目录> <parent|default|enabled|tools-cut> <iso|usb>` 检查已交付镜像与原维护 TTY。
4. `sha256sum -c SHA256SUMS` 与 `python3 scripts/audit.py .` 在解包根复核。真实截图是 QMP framebuffer，无插画、无伪截图。路径已脱敏为占位符，日志路径不应当作复验所需绝对目录。
