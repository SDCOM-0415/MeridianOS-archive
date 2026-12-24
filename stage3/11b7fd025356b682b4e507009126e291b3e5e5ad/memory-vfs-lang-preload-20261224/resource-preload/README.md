# Live 只读资源 · 引导预载与实际 TTY 选择

2026-12-24 UTC。主仓 `fbc73b3e5faa87cceb416dd3865b983b0ac09264`，树 `84a7327ca6aeb1069a6854a52873c6401a92dc44`，父 `18b274c76702fbe3c5c40600bf03028fdb478e1f`。仅 `LIVE_RESOURCES=1` 变体，范围为当前启动介质上与构建完全匹配的现有字体、OFL 许可和三语表。补充 D-025 / S3-BOOT，未勾选 3A 或整个里程碑。

## 实验环境与入口

本地 x86-64 Debian 13.7 容器；Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、GNU C/C++ 14.2、Python 3.13.5、Make 4.4.1、xorriso 1.5.6、mtools 4.0.48、dosfstools 4.2。每个干净检出逐一匹配固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 全部 11 个 SHA-256。两轮干净构建 09:34–09:40，8 次客机独占时段 09:44:21–09:48:19 UTC。以下为实际命令摘要，`transport/` 是外置夹具，非主仓文件。QEMU 使用独占的 Q35 TCG，1 vCPU、256 MiB、禁用网络，SeaBIOS bios-256k 或 OVMF 4M 及独立变量副本；只读 ISO/IDE CD 或原始 USB/xHCI，加一张 2 MiB 临时 Virtio 测试盘，不接触宿主设备。

```sh
export LC_ALL=C TZ=UTC VERSION=dev SOURCE_DATE_EPOCH=1798050328
# 两个独立默认目录，分别取 mode=1 和 0
nice -n 19 make -j1 REPRODUCIBLE=1 LIVE_RESOURCES="$mode" tools
nice -n 19 make -j1 REPRODUCIBLE=1 LIVE_RESOURCES="$mode" all check iso usb
bash verify-media.sh build
bash transport/scripts/extract.sh rsc1 from-rsc1 1
bash transport/scripts/extract.sh old1 from-old1 0
python3 -B transport/scripts/fixtures.py fallback1
python3 -B transport/scripts/check_profiles.py
python3 -B transport/scripts/compare.py
bash transport/scripts/memory.sh transport/runs/rsc1 transport/runs/rsc1/build memory3
bash transport/scripts/host_render.sh render1
bash transport/guest/validate.sh t1 'bios-iso-original uefi-iso-original bios-usb-original uefi-usb-original bios-iso-fallback uefi-iso-fallback bios-usb-fallback uefi-usb-fallback'
python3 -B transport/scripts/guests.py t1
```

## 结果

四种原包和四种回退实测全部通过，共 72 次 TTY 交互、167,040 个 QMP 实图像素。四组均在同一 PE 上只改 1 字节后切换实际数据来源，用户可见行为不变。两次采样之间启动介质和测试盘读数都没有增长，全程 0 写、0 flush，输入摘要不变。详见 `guests.tsv` 的 8 行独立记录。

## 边界与对照

- **前置检查。** 首次独立探针误将 `REPRODUCIBLE=1` 与自定义 `BUILD` 混用，Makefile 按规则拒绝。只在局部探针采用普通构建，正式对照另用两个干净检出和标准 `build`。首次提交前及精简证据隐私筛查均误中标准用户目录示例而中止；复核新增行和链接，确认路线图勾选未变，并改用通称后通过原筛查。FAT 样本均通过 `fsck.fat -n`。两条 Legacy 介质路径在 21,451、37,978、65,536 B 三种长度下均汇编为原 16,384 B；其中首尾两项只检查汇编边界，不是有效资源内容或启动测试。
- **构建。** 两配置的 5 个宿主目标、23 项 Python 测试、5 处 PE 一致性及 FAT16/FAT32 `fsck.fat -n` 均通过。相较父默认版，普通 PE 的 8 字节差异仅为 RSDS 标识，Live PE 的 20 字节差异为两个 RSDS 标识及内嵌 PE 对应的 4 字节 cksum，.text 和两份默认二阶段均未变；本次只有启用版实际开机。普通 PE 476,672 B 和 BIOS.img 1,048,576 B 两配置逐字节相同。Live PE 默认 1,018,880 B，启用 1,020,416 B，距上限 1,031,680 B 余 11,264 B。启用版增加 1,536 B 文件和 49,152 B 驻留范围，不是体积优化。三处资源文件和许可一致。头部生成与 FAT 剖面复核另过 3 项正例，24 项错误输入按预期拒绝且不产生输出。详见 `products.tsv`。
- **一次性数据。** 启动只读取当前 Live 设备，未知、缺失或错误时没有其他卷搜索。Legacy 只认打包时复核的 ESP 剖面，利用原 64 KiB 临时区；UEFI 只访问 LoadedImage.DeviceHandle 上的只读路径，读取确切长度及 EOF，关闭文件和卷根。C 先复制再逐字节核对 64 字节头、字体和全部语言字符串，只有完整匹配才一次性选择副本。消费入口返回只读指针，私有 BSS 并非独立页级写保护。
- **宿主 ASan/UBSan。** 禁用不适合当前 ptrace 环境的泄漏检查。2 次采用副本，124 次正确回退，含 26 项 UEFI 文件服务模拟案例；读入后覆盖源并重试，核对 1,026 个字符串指针，拒绝切换和部分发布。内置、FAT16、FAT32、损坏、缺失共 5 种输入分别绘制 513 条文本和 504 字形图，RGBX/BGRX 各 1×、2×，共检查 47,754,000 个像素，结果与回放均一致。
- **两项外部数据对照。** 每项只在本地镜像副本中更改 1 B，固件与引导程序、所有 PE 保持不变。ISO 仅改变 El Torito FAT16 文件的一处字形数据，保留 ISO 可见目录的正确数据；USB 仅更改 FAT32 上资源文件名，原字节仍存在但标准路径不存在。两份文件系统各自通过 `fsck.fat -n`。VM 只读挂载这些测试副本，未将它们写回任何介质。
- **客机读数。** 原包均见 `RSC v1: media copy verified; font+locale bytes=37978`，且首次实际取表的两条诊断为 `RSC v1: glyphs=media` 与 `RSC v1: messages=media`；对照完整切换到 `RSC v1: built-in fallback; no verified copy` 且两条诊断都为 `builtin`。8 张图均与父提交在同固件、同介质的 TTY 原图逐字节相同。这两条诊断以实际返回的表地址判定，不用「文件存在」代替消费结果。每次在 COM1 与 PS/2 运行 `hostname → history → lang zh-CN → history → lang zh-TW → history → lang unsupported → lang en → hostname`。从三语历史标题和错误用法提示实际帧核对每次 20,880 像素，且同组回退与原版图像逐字节一致。
- **范围。** 空白测试盘的 `MODULE unavailable id=6 status=-7` 是可选 FAT32 无可用 DATA，TTY 随后使用 RAMFS。测试结束由宿主终止 QEMU，不代表关机或物理拔盘验证。未验证默认版新提交的实际启动、真实硬件、全系统 Live 镜像、通用 FAT、低内存维护、可写叠层或页级只读；不涉及安装升级、硬盘自动写入或运行外部程序。只存文本、图像与完整日志摘要，整批 PNG 限额在汇总记录中处理。
