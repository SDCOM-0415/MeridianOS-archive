# 3A-2 / S3-IPC：非阻塞内核消息端点

2026-12-23（UTC+08），受测源码 `2df41ba047b7b5b13685b93ae71480f64ab70ef4`，树 `a0a11cb9600c334d6da1d9f814b2f8a8f1876f92`，父提交 `cff1e0625fe5918a7e9288837d846d6fec7bfff1`。外层归档按正式主仓 SHA，源码变更哈希见 `build/changed.sha256`。无远端 CI、推送、标签或发版。本轮证据不关闭 S3-IPC。

**范围**：可信内核同步上下文的无分配非阻塞 FIFO，按值复制 1–64 字节。16 个内部身份，8 个端点，每端点 8 条消息。所有者显式管理单一收发授权，必须显式退役；无进程退出挂钩、用户地址/syscall/PID ABI、进程授权、等待取消、超时、服务发现、SMP 或真机验证。两个来宾工作线程只是内核线程，不代表已跨进程联调。

- Rust 1.85.1、Clang/LLD 19.1.7、QEMU Q35 TCG 单核、256 MiB，SeaBIOS VBE 1024×768 和 OVMF GOP 1280×800；不挂载宿主磁盘，不开网络。存档仓 Raw 固定工具版本由 Makefile 按项目清单核验。
- 干净检出 `IPC_ENDPOINTS=1` / `=0` 各构建 `all check iso live-usb`，普通/Live PE 符号表分别查核 9 项/0 项 IPC 符号，各跑双固件 smoke。非法 `IPC_ENDPOINTS=2` 按预期拒绝，日志保留。ISO/USB 仅构建；不报告本轮安装或 USB 启动。常规 smoke 的 #UD 诊断是既有预期负例。
- 宿主对真实 Rust 对象运行 C 夹具（C ASan/UBSan，Rust 不插桩，关闭 LSan），验证无效上下文、按值复制/前缀零尾、FIFO 组满和环回、权限与状态、无效长度、主动撤销与退役、发送方结束后排空、接收方更换前丢弃、关闭和重新分配、两个容量边界、2,048 次生命周期轮回。没有直接观测队列擦除物理位置；测试验证前任消息不会送给后任及重用后返回零尾。
- 外置夹具只在测试工作树增加两个 C 文件，并向 `main.c` 加一个调用。生产代码不启动端点、没有入口线路。两固件运行同一测试断言，包括 IRQ 禁用上下文、两条真实内核线程之间先后传递 128 条 FIFO 消息、显式退役、调度/TTY 和关机。外置夹具各留两张真实 QMP 截图，另有 28 张正式 smoke 图。见 `guest/*-ipc-boot.png`、对应串口及 QMP 日志。
- 启动快照在 `IPC: capture boot` 后暂停，不把任何测试夹具提交到主仓。

复现：在干净测试工作树中运行本包的 `bash tools/build.sh OUT PROBE CACHE`（使用绝对的工具脚本路径；PROBE 为独立干净且尚未构建的同提交工作树，CACHE 为由 Makefile 预取的固定工具缓存）；然后分别执行 `python3 -B tools/guest.py OUT/guest bios PROBE`、`... uefi PROBE`。源码范围可从干净工作树用 `python3 -B tools/source.py PROBE` 复核。若并行重复生成测试夹具，`fast-probe-*` 记录用于采集截图的那次，`probe-*` 是独立构建复核。解包后的结果可用 `sha256sum -c CONTENTS.sha256` 和 `python3 -B tools/audit.py` 离线复核。
