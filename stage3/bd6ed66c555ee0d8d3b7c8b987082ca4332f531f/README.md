# Meridian OS 3A：Live 的 `disk mbr` 维护入口

发布父 `65f40df48b66bd64c2972774f1ebb60c4ab2f617`，树 `695adbe50a2c3b1391b5a6761de098ff8f28c5a2`。本地候选 `c9ed9ef5acc9bf1e141dbe49a5eccb97abdaf83c`，树 `0bd6f9b3f20b0664318806094034b297166e6b43`。未推送。固定工具版本见 records/environment.log；真实来宾为单核 256 MiB Q35 / TCG 的 SeaBIOS 与 OVMF，非真机。

仅 `MBR_CHAIN_DIAG=1` 的 Live 提供 `disk mbr <1..4>` 和三语帮助。编号是当前清单，不是稳定身份。命令以可兼容可选尾部的存储模块引用包住缓存清单与同一选盘检查，当介质身份、读期代次、尾部完整性或引用释放失败时不显示表项。只显示主分区、扩展容器和逻辑分区的类型及右端排他的 LBA。无表不代表空盘；保护/混合 MBR 保持拒绝，GPT 使用既有命令。命令不借旧菜单权限、不会自动选盘或进入写盘诊断；不改旧驱动、写盘、挂载、安装、真实根或 3B。S3-DISK-2 仍未整项完成。

- 固定工具四套独立干净 `all check iso usb`，20 个实际介质载荷。默认及精确父普通 PE 477696 B、Live 1020928 B（余 10752）；默认机器码、数据与布局完全一致，差异仅调试 ID/嵌入普通校验和。启用 Live 1025536 B（余 6144），裁剪 891904 B。普通镜像无新 ABI、代码或命令，现有上限 1031680 B 不变。
- 生产 Shell 解析及模块客户端原文的 31 项 ASan/UBSan 宿主测试，包括旧 ABI、拒绝错序号/截断清单、部分报告不发布、release 失败清零。此处的错误生命周期用宿主 mock，不声称实机触发了普通的 module release 错误。
- 双固件实际**未插桩** 22 次专项冷启、94 个命令窗口：两个合成数据盘独立选盘，COM1/Virtio 与 PS/2/AHCI 分别只读三个表扇区，未选盘不读；缺参、非法、近似别名、不存在编号及各种坏表明确拒绝。真实晚 EBR EIO 两总线均错误且无部分输出；旧 AHCI 容量、Virtio 只读媒介拒绝不变。英简繁 help 实机，全部合成媒介 SHA 前后一致，读查询窗口零写、零 flush。
- 四配置各 BIOS/UEFI ISO/USB 冷启共 16 次；未选项的旧菜单只打开和 Esc 退出，未执行动作。精确父和启用编译的普通映像各冷启两链，均不提供新命令（直接启动既有普通介质，不重新安装，不宣称安装器回归）。另四次原版测试 smoke；其原有可逆小盘写操作不是零写结论的一部分。
- 构建、第一条 BIOS 正例、完整专项及原版过程独立保留。代表图来自真实 QMP framebuffer，文件未人工绘制。前一增量（存档中的正式父对应条目）已经记录内核实现自身历史构建/裁剪夹具失败，本包单列本次结果。

## 复验

1. 固定项目工具 SHA 缓存后，在精确候选与精确父分别 `make -j4 BUILD=... [MBR_CHAIN_DIAG=1|SHELL_TOOLS=0] all check` 以及 `make -j3 BUILD=... [...] iso usb`。用 scripts/compare-pe.py 和 scripts/verify-media.sh 比大小和嵌入载荷。
2. 从精确候选运行 `python3 scripts/extract-host.py <candidate> > host-production.inc`，将 scripts/host.c 与生成的 include 放同目录或用 `-I` 指定；`cc -std=c17 -Wall -Wextra -Werror -g -fsanitize=address,undefined -I<candidate>/include host.c -o /tmp/mbr-cli-host`。运行 `ASAN_OPTIONS=detect_leaks=0 /tmp/mbr-cli-host`。
3. 真实专项 `python3 scripts/guest.py <启用配置的未插桩 BUILD> <记录目录> <bios|uefi> <case>`，case 为 good cycle covered hybrid eio-v eio-a bound outside emptytable cap64 virtio-ro。只创建一次性合成盘。原版对照 `python3 scripts/boot.py <记录目录> <固件> <BUILD> <parent|default|enabled|tools-cut> <iso|usb|ordinary>`，两种当前开关分别另跑 `make BUILD=... QEMU_ACCEL=tcg [...] smoke-bios` 和 `smoke-uefi`。
4. 解包后运行 `sha256sum -c SHA256SUMS` 和 `python3 scripts/audit.py .`；路径状态脱敏为占位符。
