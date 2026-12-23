# Meridian OS 3A-4：内核 PTY 显式清除未提交整行

验收精确父 `3a7338a4e46c4505b99f9aa1ce533d90e2142b3a` / tree `fb4d9d0c9a96b08ef6991cf587240c6c5043dfb6`，候选 `bf94ed2d66f941d9d34e896bb5050019f6782a1b` / tree `041ed6e83a468811bf15d6e7b33e2f954414a5a9`。2026-12-23 UTC，固定 Clang/LLD、Rust、NASM、QEMU 工具记录见 records/environment.log。SeaBIOS / OVMF，Q35 TCG、单核 256 MiB；非真机、非 KVM。

- `PTY_LINE_CLEAR=0` 默认；开启后仍由受信 BSP 的存活从端所有者显式选择 `OS_PTY_LINE_CLEAR`。主端 0x15 在该无回显模式只清未提交行，不产生一字节、新就绪级别、EOF 或信号；保持两方向已提交字节与既有读写规则。同写批中后续遇非法输入或容量不足则恢复清除前待行及既有环，旧 raw/line/line_echo 不变；后续 LF/CR 仍按原规提交，空行清除本身不是提交。真实 TTY 仍用自己的旧 Ctrl+U，不连接 PTY 夹具。无进程、用户接口、信号、会话、GUI 或 3B；不勾 S3-RUNTIME-3。
- 宿主实际 Rust PTY/EventSet 等对象，以 C ASan/UBSan 跑关闭 19 / 开启 70 个表驱动操作，另各有 16,384 个旧环容量模型操作和原有双向/事件/停启校验。覆盖授权、复用、最大 127 字节行、行满退回、空行行为、原字符提交、非法与满环两种事务回滚、无回显、双向保留及两种关闭顺序。原始失败：产品编译宏撞模式枚举、宿主 C 的 EOF 宏撞名、外置来宾缺日志声明；分别修改构建宏/外置宏/外置 include 后通过，原日志及对应源码/差量保留。
- 精确父、默认、开启、裁剪各自 clean all/check/iso/usb，实际介质载荷 20 次逐字节比对。默认普通 477,696 B、Live 1,020,928 B，原版机器码和布局逐字节一致（仅调试 ID、嵌入普通校验和变动）。开启普通 478,208 B、Live 1,021,440 B（原上限 1,031,680 B、余 10,240 B）；裁剪 Live 1,005,568 B。外置夹具默认 1,022,976、开启 1,026,048 B，均不作为产品发布。
- 真实双固件各用默认/开启夹具冷启一次，用 COM1 与 PS/2 发出相同的外置命令，两次返回字节一致；合成 PTY 单独测试，实际串口/PS/2 的维护 TTY Ctrl+U 另行键入并验证。4 次夹具均无资料盘，光盘前后 SHA 相同且操作窗口 QMP 无追加光盘 I/O、零写/flush。未插桩的 16 条 ISO/USB 冷启验证原命令/帮助/VT 切换、无夹具入口，另 4 次固定工具原版 smoke。旧原版 smoke 可能可逆地写其合成测试盘，与此处只读窗口分开。

## 复验

1. 从精确父和候选各自全新 BUILD，用已核固定 SHA 工具缓存跑 `make -j3 [PTY_LINE_CLEAR=1|PTY_PAIRS=0] all check`、`make -j2 [...] iso usb`；用 tools/compare-pe.py 比精确父与默认，tools/verify-media.sh 验实际载荷。原版单独运行 `make QEMU_ACCEL=tcg [...] smoke-bios` 与 `smoke-uefi`。
2. 在候选根运行 `bash tools/host.sh <独立宿主输出目录>`（脚本位于包内，应传绝对路径）。不使用可执行夹具测试任何真实系统或外部程序。
3. 独立同树测试检出中执行 `python3 tools/fixture.py <包内 tools 绝对路径>` 后使用 `make ... all iso` 分别建默认与开启夹具。运行 `python3 -B tools/guest.py <BUILD> <输出目录> <bios|uefi> <default|enabled>`；原版以 `python3 -B tools/boot.py <输出目录> <固件> <BUILD> <parent|default|enabled|pty-cut> <iso|usb>` 复现。真实帧直接由 QMP framebuffer 捕获。
4. 解包运行 `sha256sum -c SHA256SUMS` 以及 `python3 tools/audit.py .`。日志绝对路径已脱敏为占位符。
