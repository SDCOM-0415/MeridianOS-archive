# Meridian OS 3A-3：Live 只读磁盘启动缓存

正式父 `a3d5249bca46df4ca118c72198431e55e0421e62` / tree `59e71b5d43c5e475fef5a7ea568e1a778b7718bc`；候选 `28efd098354bc1b00dcd11fc4bce7813459885f3` / tree `31f5a6304759f9f12d8f9161d68bef14a589488a`。测试日期 2026-12-23 UTC，固定工具版本见 records/environment.log。单核 256 MiB Q35 TCG SeaBIOS/OVMF，未在真实电脑或 KVM 验证。

- `DISK_INFO=1` 仅向 Live 的现有命令族加入 `disk info <1..4>`，默认关闭，并依赖 Shell 工具。显式一号对应启动清单，不是身份或授权。不读取数据、分区、设备寄存器或新 IDENTIFY；没有任何写/flush、设备重新探测、安装复检或菜单调用。仅复用缓存清单与几何 v1（回报前核对序号、总线、端口、来源及报告单位）。清单不完整/忙/不一致不给部分报告。
- 驱动请求单位、逻辑/物理扇区和来源分开；FLUSH 与介质只读各自按支持位报告 yes/no/unknown。启动候选、保护或不可用均不是实时状态，也不授权安装/修改。只在可信的 512/512 和 512/4096 两值同时存在时分别标 512n 和 512e。真实 QEMU ATA 512e 在两固件均确认为 512/4096；配置成 512n 的另一枚 SATA 盘 ATA 缓存物理仍未知，不拿 QOM 设置替代设备报告。可信 512n 只在宿主明确的正例验过，4Kn 未识别、未支持，不声称四类实物均验证。legacy Virtio 的 512 只是请求单位，现代仅示枚举而不使能。S3-BLK/S3-DISK-1 整项未勾。
- 产品 Shell C 原文由外置 C fixture 用 ASan/UBSan 测 28 项：严格解析、只认 Live、缺席/忙/溢出/缓存冲突、可信 512n/512e、未知与无刷盘独立输出。宿主计数证明无非法路由、普通模式/错误参数无底层查问。另行真机理外置来宾在 PCI 配置、ATA 请求、IDENTIFY、AHCI MMIO 所在例程与 Virtio 请求入口插计数，启动每类均曾非零；真实维护命令窗口五类全为零。只对已插入入口做计数，不把 QMP 当作 PCI/MMIO 证据。
- 未插桩的 8 双链专项：两固件分别混合 Virtio/AHCI（含启动时保护 512e 和不作授权状态）、无法识别/只读、清单上限溢出、空清单；混合正例在串口与 PS/2。两外置计数启动另列，合成资料盘和 Live ISO 前后整盘 SHA 一致，QMP 窗内均无新读、写或 flush。另 16 未插桩原版 Live ISO/USB 冷启、2 条非 Live 的开启构建普通冷启（未执行安装或升级）及 4 原版 smoke；后者固定的测试盘可逆写入与零写专项分开。
- 默认普通 477,696 / Live 1,020,928 B，各段与精确父代码布局相同，只有 CodeView ID 及嵌入普通校验差异。仅开启 Live 1,023,488 B（原限 1,031,680，余 8,192），普通 477,696 B（仅 CodeView ID）；裁剪 Live 891,904 B，外置计数夹具 1,024,000 B。四套 all/check/iso/usb 和 20 实物嵌入载荷皆可复核。第一次用“整幅 Live 应相同”的评估脚本比较已启用和默认，既然功能只加在 Live，本来就不同；原错误对照保留，另精确比普通 PE。

## 复验

1. 在精确候选和父树使用固定归档工具查验并串行 clean `make -j3 [DISK_INFO=1|SHELL_TOOLS=0] all check`、`make -j2 [...] iso usb`。默认及开启再用原 `make QEMU_ACCEL=tcg [...] smoke-bios|smoke-uefi`。包内 tools/compare-pe.py 支持 `--ordinary-only`，tools/verify-media.sh 验 5 处实际载荷。
2. `bash tools/host.sh <候选源码> <外置宿主输出目录>`；原文提取与 mock 计数测试不接真实设备。
3. 未插桩 `python3 -B tools/guest.py <BUILD> <OUT> <bios|uefi> <mixed|reject|overflow|empty>`。另在独立候选工作树运行 tools/fixture.py，构建 `DISK_INFO=1 all iso`，以同脚本 `fixture` 跑真实硬件入口计数。原版回归 tools/boot.py 参数为 `<OUT> <bios|uefi> <BUILD> <parent|default|enabled|tools-cut> <iso|usb|ordinary>`。不使用真实磁盘。
4. 解包后运行 `sha256sum -c SHA256SUMS` 与 `python3 tools/audit.py .`。截图源为真实 QMP 帧，无拼图或生成画面。
