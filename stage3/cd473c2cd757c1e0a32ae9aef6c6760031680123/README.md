# Meridian OS 3A：在 Live 中独立核证 GPT 主备

正式父 `bd6ed66c555ee0d8d3b7c8b987082ca4332f531f`，树 `0bd6f9b3f20b0664318806094034b297166e6b43`。本地候选 `9f1f0957a95a6de4981a4c8df647c2e1578bd5be`，树 `c965e6504a0829b1d4e676682ff16c07175b6c07`。未推送。固定工具版本见 records/environment.log；真实 SeaBIOS/OVMF TCG，256 MiB、单核、Q35，非真机。

## 结果与边界

- `GPT_COPY_DIAG` 默认关闭。仅 Live 的可信 BSP 选定一个既有传统 Virtio/AHCI、未挂载的受保护资料盘；在已验证 512 B / 128×128 B GPT 定型布局上最多读 67 个固定扇区，不跟随任意指针。返回两份副本分别在哪个阶段通过/失败以及是否一致，不选表、不修复、不交出 GPT 标识/分区行/句柄。不把 CRC 当身份认证，不确定谁新或何者可信；原 PARTUUID 行为、启动、安装、挂载和写盘策略不变。无产品新 Shell 命令。
- 26 种双固件实际来宾（104 个命令观察窗口）：有效镜像、仅主通过、仅备通过、双方均通过但内容不同、都未通过、未知布局、混合保护 MBR、以及有孤儿头而保护 MBR 不存在；详情中的“通过”只指结构。对真实主头 Virtio EIO，备表不查；对真实末备表 AHCI EIO，已观察的主表通过绝不继续认证。异常与分歧盘仍不能用旧 PARTUUID 发布结果，健康盘继续使用旧行为。全部临时盘和光盘前后完整摘要一致，QMP 写与 flush 皆 0。256 项超出定型布局的正经非坏变体另最终两链复验（数组 32768 B、首可用 LBA 66、CRC 自洽）；原仅改计数的样本作为最初夹具保留。
- 四配置 clean all/check/iso/usb，20 个实际载荷比对。默认普通 PE 477696 B，Live 1020928 B，机器码/布局与精确父相同，仅调试标识及嵌入普通校验不同；开启 Live 1025024 B（原上限 1031680，余 6656），裁剪 891904 B。16 条未插桩 Live BIOS/UEFI ISO/USB 回归和 4 次固定工具原版 smoke；原版 smoke 的可逆合成盘写后复原不计入零写结论。
- Rust 精确解析器由 C 的 ASan/UBSan 夹具驱动（Rust 原生优化对象），30 个矩阵 + 3 个直接输入检查。C 桥接原文另有 11 条 ASan/UBSan 检查，覆盖最终身份复核失败清零、读取期间 epoch 变化不误判成真实 I/O、新地址不读盘、排除已挂载/系统用途数据。记录首次 Rust 类型错误、第二次 freestanding 链接错误、首轮不完整变体夹具以及正常回归，不把恢复计划/写盘或 S3-DISK-2 整条标为完成。

外置测试截图中的 `xgpt` 只在隔离夹具，不是产品命令。数值可从 include/os/gpt_copy_diag.h 解读：主/备 0=未检查、1=结构通过、4=表头 CRC、6=数组 CRC、8/9=表头/数组读错；总一致性 0=不确定、1=一致、2/3=仅一侧通过、4=两份分歧、5=两侧都未通过。该报告不构成任何实际磁盘写入或修复依据。

## 复验

1. 精确候选与精确父，各组合用独立 BUILD 和固定缓存，运行 `make -j4 BUILD=... [GPT_COPY_DIAG=1|SHELL_TOOLS=0] all check` 与 `make -j3 BUILD=... [...] iso usb`，再用 scripts/compare-pe.py 和 scripts/verify-media.sh。原版 smoke 执行 `make BUILD=... QEMU_ACCEL=tcg [...] smoke-bios` 和 `smoke-uefi`。
2. 独立测试工作树应用 scripts/fixture.py scripts/fixture.inc；以 `GPT_COPY_DIAG=1` 构建 all iso。对两固件运行 `python3 scripts/guest.py <夹具BUILD> <记录目录> <bios|uefi> <case>`；场景 good-v good-a bad-ph bad-bh bad-pa bad-ba split both offlayout hybrid orphan eio-ph-v eio-ba-a。原版使用 `python3 scripts/boot.py <记录目录> <固件> <BUILD> <parent|default|enabled|tools-cut> <iso|usb>`。
3. 在精确候选用 `rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=2 --cfg os_gpt_copy_diag src/kernel/partuuid.rs -o gpt-host-rust.o`；编译 `cc -Iinclude -Isrc/arch/x86_64 -g -fsanitize=address,undefined scripts/host.c gpt-host-rust.o -o gpt-host`。同样用 scripts/host-binding-extract.py 提取 C 原文和 scripts/host-binding.c 建模拟桥接单测。两个宿主运行用 `ASAN_OPTIONS=detect_leaks=0`。
4. 解包运行 `sha256sum -c SHA256SUMS` 和 `python3 scripts/audit.py .`。全部截图均真实 framebuffer；脱敏占位符不代表需要保留原绝对路径。
