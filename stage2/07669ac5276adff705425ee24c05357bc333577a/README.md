# Shell 补全、历史与交互安装验收

- 日期：2026-12-21（北京时间）。主仓 [07669ac5276adff705425ee24c05357bc333577a](https://github.com/KSL-SERVER/MeridianOS/commit/07669ac5276adff705425ee24c05357bc333577a)，基线 `1d4b2d34cfc0b8b7948703b2857fc66dff33cdfe`。实际干净构建源码树 `fecf696e0b9a11885b3559888a8cafdd6aa94912`（本地 `0cf5568`），推送前再改了路线图勾选和一个头文件注释，无可执行代码差异。
- 环境：自己的 Debian 13 x86-64 容器，无 KVM；QEMU 10.0.13 q35/TCG，通过 QMP 核对加速器。OVMF GOP 1280×800 与 SeaBIOS VBE 1024×768。Rust 1.85.1、Clang/LLD 19.1.7、NASM 2.16.03。工具固定 `1e0f8af18dbf9bf11da62aa5f7c1f7ce18d38eda` 并逐文件校验。见 [环境](environment.log)、[构建 SHA](final-source.log)、[产物校验值](image-checksums.log)。
- [双固件 smoke](full-smoke.log) 通过：冷启动/重启、调度、PIT、PCI、virtio 诊断往返和恢复、TTY/原始输入/回显/虚拟终端与故障自测；`make -j4 all check iso live-usb` 与关闭五个可选模块的裁剪构建也通过。
- Shell：同一测试从真实 PS/2 与 COM1 注入，在两固件 RAMFS 下通过；安装冷启动之后的两固件 FAT32 再走同样的串口矩阵。验证命令唯一匹配、多候选、相对/绝对路径与大小写、当前目录、非路径参数不补全、12 条历史的临时草稿与光标、左右/Home/End/Delete/退格、跨软换行、ASCII/CSI/SS3、原始模式、错误输入和 VT 切回像素。
  - [BIOS 键盘候选画面](shell/bios-ramfs-ps2-file-candidates.png)，[UEFI 串口历史画面](shell/uefi-ramfs-serial-history-and-edit.png)。
  - 宿主 ASan/UBSan：五组 [TTY 边界](host/final-lineedit.log)；RAMFS 52 项、FAT32 53 项 [补全与目录枚举](host/final-completion.log)，Tab 无磁盘写入或刷盘。LeakSanitizer 在容器不可用，记录限于 ASan/UBSan。
- 向导：SeaBIOS 与 OVMF 都从 Live ISO 启动，枚举两个未标记空盘，选第二枚 128 MiB 盘并分别以 Legacy 或 UEFI 安装；错误盘号、Ctrl+C、尾随 Tab 都未写盘，未选磁盘哈希从头至尾相同。核对 MBR 活动分区/GPT 保护 MBR，关机后不挂载 ISO 或第一块盘，从所选盘启动 TTY 并识别 FAT32 DATA。见 [BIOS](final-bios-wizard.log)、[UEFI](final-uefi-wizard.log) 与启动/安装串口记录。
  - [BIOS 选盘](installer/bios-install-wizard-disk-list.png) · [UEFI 安装完成](installer/uefi-install-wizard-complete.png) · [简体选盘](installer/additional/uefi-matrix-v2-selection-simplified-list.png) · [繁体引导选择](installer/additional/uefi-matrix-v2-selection-traditional-mode.png)。
  - [额外验证](installer/additional/README.md)：SeaBIOS ISO 选第二块 64 MiB 盘到 RAMFS；OVMF USB 选第二块 128 MiB 盘到 FAT32；只读、32 MiB、不为空（末扇区非零）、五盘上限、旧标记自动化路径。相对路径细节和原始日志见其中的日志压缩包。
- 无兼容磁盘：两条固件路径上，`disk` 说明未写入并报告 RAMFS；`install` 给出接盘再重启的提示。英、简中、繁中都实测。见 [BIOS](final-bios-nodisk.log) / [UEFI](final-uefi-nodisk.log) 和 [截图](diagnostics/uefi-no-disk-friendly-disk-status.png)。

## 重跑

从主仓根目录先执行 `make -j4 all check iso live-usb` 和 `make smoke`；按阶段手册准备 QEMU/固件。对 `bios` 与 `uefi` 各跑：

```sh
python3 -B /path/to/shell_edit_guest.py --build build --tools "$(make -s tools-dir)" --out /tmp/new-report --firmware bios
# 将 bios 换为 uefi；分别再追加 --fat32 --wizard 和 --no-disk --wizard
```

测试脚本和日志存于本目录和 [完整复现与日志包](complete-logs-and-repro.tar.gz)，截图均为实际 QMP 扫描输出。日志包保留原版 Tab 不支持的预期失败、工具链安装/检出并发时的构建失败、Rust 扫描行的宿主链接与回显边界中间尝试、补全测试夹具更新回调枚举前的失败，以及复测。归档没有宿主或测试磁盘镜像、构建缓存或凭据。当前向导仅选择可写、支持刷盘、经全盘检查为空的 64/128 MiB transitional Virtio 磁盘；不代表已验收真实硬盘、任意尺寸、SATA/NVMe 或 KVM。没有日常 CI 手动触发、发版或推标签。
