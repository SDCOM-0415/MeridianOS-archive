# Meridian OS 阶段 2：Shell、FAT32 DATA 与双固件安装验收

日期：2026-12-21（UTC+8）。主仓交付 `1d65759865a8036a37132a0e362773a30e1bce57`；实际测过的代码树 `a1ce63d52b17aea0e9c7fc8cbe4df110892ce0f4` 对应含同代码的主仓提交 `723c43d4d22114695c07f17ccc66300a64b5b79a`；本地原始 SHA 见 [source-sha.txt](source-sha.txt)。交付提交只在该树上补 README 与设计、引导、验收文档。

环境：独立 Debian 13 x86-64 容器，QEMU 10.0.13 q35/TCG（无 KVM），SeaBIOS 1.16.3 与普通 OVMF 4M，Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03。仅操作新建的文件镜像；没有使用宿主磁盘、Codespaces 或真实硬件。

| 验证 | 结论与记录 |
| --- | --- |
| 干净检出 `make -j4 all check iso` | 5 个宿主 C 测试与 16 个 Python 测试通过；两条 El Torito 目录项通过。见[构建摘要](build-summary.log)、[构建产物 SHA-256](image-checksums.log)。 |
| `make smoke` | UEFI / Legacy BIOS 冷启动与重启、调度、virtio 读写恢复、PS/2、串口、VT 与原始模式均通过。见[冒烟记录](smoke.log)和[截图、串口](boot-tests)。 |
| 干净重建的 ISO | 从同一正式候选 ISO 分别走 SeaBIOS / OVMF 光盘引导，安装至仅含标记的 128 MiB 虚拟盘。确认取消不写盘；按所选模式分区和安装，移除 ISO 后直接启动。文件和繁体设置跨 QEMU 进程保留，分区表、引导分区和非 DATA 写入区的 SHA-256 不变。[记录与截图](clean-iso)。 |
| FAT32 功能与拒绝用例 | 同源码的独立候选 ISO（SHA-256 `8418ec9b33566599b3590abe3b41a50e8dba7adea61aa93a2e551f534447327b`）做更完整的 14 次双固件测试：目录与文本文件各命令、1024 / 1025 字节边界、跨进程持久化；无盘、只读、坏 BPB、FAT 副本冲突均明确降级，未改盘。分区表和引导区前后逐字节一致，`fsck.fat -n` 返回 0，mtools 读回三个文件逐字节一致。见 [Legacy](legacy/full-test.log)、[UEFI](uefi/full-test.log)。`Free cluster summary uninitialized` 指安装器留空的可选 FSInfo 缓存，并非 `fsck.fat` 判定磁盘损坏。 |
| 宿主故障边界 | [FAT32](host/fat32.log) 覆盖重挂载、双簇文件、重复/循环链、9 个写入/刷新错误边界；[安装器](host/host-data.log) 含 64/128 MiB 两种大小、两种固件、992 个模拟写入失败位置及 GPT/FAT 检查。[RAMFS](host/ramfs.log) 单独通过。 |
| 可裁剪模块 | 五项分别关掉可构建；全关可在两种固件进入基础 TTY，帮助和命令不暴露缺失的功能。见[构建组合](configs-summary.log)与[截图](optional)。不承诺运行时装卸。 |

64 MiB 初版、未带数据卷的回归与失败尝试保留于[此前 Shell / 安装阶段证据](https://github.com/SDCOM-0415/MeridianOS-archive/tree/9ddce66bb63a1d4f670663b0fb9f7a9ff717f34a/stage2/ce854e212f28e397796e0db9b609edeb13c65424)。本轮未进行真机、VMware、KVM、Secure Boot 或掉电事务恢复验证。未推版本标签，未触发日常构建 CI。测试屏幕为 QMP 实际帧缓冲截图，PNG 压缩验证像素一致。

## 复现

在主仓根目录运行，`EVIDENCE` 指向本目录的本机副本；QEMU 可用普通 OVMF，必要时设置 `OVMF_CODE` 和 `OVMF_VARS`。FAT32 综合测试需要 Python 3.11+、Pillow、dosfstools、mtools。

```sh
make -j4 all check iso
make smoke
TOOLS=$(make -s tools-dir)
PYTHONPATH="$PWD/$TOOLS" python3 -B "$EVIDENCE/fatcheck.py" \
  --iso build/MeridianOS-x86_64.iso --out ./stage2-fat32-evidence
make BUILD=build-min SHELL_TOOLS=0 SHELL_RAMFS=0 SHELL_FAT32=0 \
  SHELL_LOCALE=0 INSTALLER=0 all check iso
PYTHONPATH="$PWD/$TOOLS" python3 -B "$EVIDENCE/shell_qemu.py" \
  --iso build-min/MeridianOS-x86_64.iso --minimal --out ./stage2-min-evidence
rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort \
  -C opt-level=2 -C no-vectorize-loops -C no-vectorize-slp src/kernel/fat32.rs \
  -o /tmp/meridian-fat32-host.o
cc -std=c17 -Wall -Wextra -Werror -Iinclude "$EVIDENCE/host/fat32.c" \
  /tmp/meridian-fat32-host.o -o /tmp/meridian-fat32-test
/tmp/meridian-fat32-test
SRC=$PWD; (cd "$EVIDENCE/host" && bash run.sh "$SRC")
```
