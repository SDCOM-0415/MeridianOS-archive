# Meridian OS 3A：Live 下显式 `disk gpt` 只读命令

正式父 `cd473c2cd757c1e0a32ae9aef6c6760031680123`，树 `c965e6504a0829b1d4e676682ff16c07175b6c07`。本地候选 `95084885e169f9e8136a39c0246f3602334e0837`，树 `3fc6ce89cbec2ad978b0d30ba4ef6b7ef6f3ac97`。未推送。固定工具版本见 records/environment.log；QEMU 是单核 256 MiB Q35 TCG 的真实 SeaBIOS/OVMF，未验真机。

- 仅开启 `GPT_COPY_DIAG=1` 的 Live 提供显式 `disk gpt <1..4>` 及英/简/繁 `help disk`。编号为当前清单且无默认选择；它借用既有单盘缓存与只读 API 的识别/代次核验，不探测分区之外的地址、不进入旧菜单或文件读取。命令在自身报告里不显示 GPT GUID、扇区表行或任何修复计划；不决定谁更新，不选表/写/挂载，不动安装、真实根和 3B。CRC 不是认证；没有保护性 MBR 也不说明盘是空盘。
- 单侧或双侧完整通过、至少一侧确定坏、合法但非定型无法判断、读错误都分开显示。真实读错误只描述失败阶段，不能宣称早先见过的另一侧通过；客户端另覆盖释放失败清零。原 `disk partuuid` 行为不变，旧入口对健康盘继续返回原结果，对损坏/分歧盘没有分区发布。不勾 S3-DISK-2 整项。
- 宿主 ASan/UBSan 检查 36 项，使用 Shell 解析和模块客户端原文。精确父、默认、开启、裁剪、双开五组独立 clean all/check/iso/usb，25 个介质内嵌载荷逐字节比对。默认 1020928 B（余 10752），启用 1026560 B（余 5120），裁剪 891904 B。GPT+MBR 同开 1031168 B，仅比原上限 1031680 B 小 512 B；这是目前固定工具验证构建的余量，两个开关不改默认，不表示还能叠加其他开关。默认机器码、布局与精确父一致，只差调试 ID 及内嵌 checksum；启用/双开的普通 PE 477696 B 和父只差 CodeView ID，无新增普通 ABI。
- 28 个未插桩资料盘来宾（142 实际命令观察窗口），包含同开构建每固件一个真正双盘测试：Virtio GPT 与 AHCI MBR 单独读，各不触碰另一盘。真实早主头 Virtio EIO 和晚备数组 AHCI EIO 各两固件验证，未知布局例用范围和 CRC 均自洽的 256 项；只读条件下前后完整媒体 SHA 一致，比对期零写/零 flush。非法参数、近似命令、未列序号产生零 I/O，PS/2 和 COM1 均有实际覆盖。
- 20 个未插桩 Live 冷启（父/默认/开启/裁剪/双开 × ISO/USB × BIOS/UEFI），4 个普通镜像直接冷启（父或双开构建的普通 PE，各两链，无重新安装），4 个固定原版 smoke。旧 `disk` 菜单可打开和 Esc 退出，不选择旧动作，原帮助内容保持。原版 smoke 既有的可逆小盘写后复原不计入专项零写。首条 BIOS 资料盘真图/日志独立留存；本次仅有预期负例，前一 parser 增量的首次构建失败见正式父档案。

## 复验

1. 固定项目工具 SHA 缓存后，在精确候选与正式父使用独立 BUILD 执行 `make -j4 BUILD=... [GPT_COPY_DIAG=1|SHELL_TOOLS=0|GPT_COPY_DIAG=1 MBR_CHAIN_DIAG=1] all check` 和 `make -j3 BUILD=... [...] iso usb`。用 scripts/compare-pe.py、scripts/compare-ordinary.py 与 scripts/verify-media.sh 检查原版二进制。原版 `smoke-bios` / `smoke-uefi` 用 `QEMU_ACCEL=tcg`。
2. 在候选运行 `python3 scripts/extract-host.py <候选> > host-production.inc`，和 scripts/host.c 同目录；`cc -std=c17 -Wall -Wextra -Werror -g -fsanitize=address,undefined -I<候选>/include host.c -o /tmp/gpt-cli-host`，`ASAN_OPTIONS=detect_leaks=0 /tmp/gpt-cli-host`。
3. 使用启用的**原版**固件产物 `python3 scripts/guest.py <BUILD> <记录目录> <bios|uefi> <case>`。场景 good-v good-a bad-ph bad-bh bad-pa bad-ba split both offlayout hybrid orphan eio-ph-v eio-ba-a；combo 使用同开原版 BUILD。额外对照 `python3 scripts/boot.py <记录目录> <固件> <BUILD> <parent|default|enabled|tools-cut|combined> <iso|usb|ordinary>`。
4. 解包运行 `sha256sum -c SHA256SUMS` 与 `python3 scripts/audit.py .`。全部 PNG 都是真实 QMP framebuffer；已脱敏的路径仅以占位符表示。
