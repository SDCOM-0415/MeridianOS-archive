# S3-DEV 可选 Virtio-blk 队列状态

最终主仓源码、树及正式父见 `source.txt`。此前默认开启的候选 `673ba05ccf4a00522c9172ac76092ce3e2e27112` 及运行、镜像大小有独立记录（`source-first.txt`、`virtio-state-first.patch`、`final-vs-first.patch`、`first-guest/`）；未推送。

- `VIRTIO_STATE_DIAG=1` 在已有 `pci tree` 的 Virtio-blk 1001/1042 行附加有限状态，要求原 `SHELL_TOOLS=1`，默认 0。默认关闭时保留正式父的树输出/帮助和全部旧默认功能。只在一份 PCI 枚举行与已有缓存相符时提供已观察到的阶段；缺记录不猜原因；库存超限、全局 direct-DMA 策略、校验拒绝及现代-only 各自区分。
- `queue-bound` 是驱动记录，不是新活性检查或可读写证明；`queue-stopped` 是已设置过队列而后停用，不是解除 MMIO/PIO/DMA 保留的证明。诊断方法不访问设备或发命令，不增加设备序列号、内存或队列地址，不改变绑定、IRQ、DMA、根卷、运行时重置、磁盘写策略、公开用户 ABI，也未交付 AHCI 状态、热拔插或通用设备注册表。S3-DEV 原有未验收项保持原状。
- 固定宿主 UBSan 夹具实际编入 Virtio driver 文件的 getter、C 静态缓存与 IOMMU 状态替身，检查 24 个阶段及失配，快照未修改；链接器中没有 PCI、端口或磁盘 API 能供快照调用。Make 选项非法值和禁用 Shell 工具时选择诊断的拒绝也实测。
- 实机证据范围仅 QEMU Q35 TCG 单核，SeaBIOS / OVMF，两者使用实际未插桩 ISO / USB。对照包含默认旧输出、诊断启用、纯 `SHELL_TOOLS=0` 裁剪和正式父。启用态另外测试无 Virtio、已绑定、现代-only、只读介质拒绝、超过 4 个库存、virtio-iommu 实际宣告 VIOT 并由原策略跳过、只读块检查的正常对照及人为 EIO。
- EIO 只在新建 64 MiB 全零盘的合成 QEMU blkdebug 上针对 sector 1。已有 `disk partuuid` 合法读触发错误并按老路线停用，前后的两个 `pci tree` 查询窗口各自无读、写、flush 或失败计数变化；普通查询不触发故障。旧 BDF/保留 PIO 字段在故障前后未变，另验证未注入 EIO 的同样空盘普通只读诊断正常。证据只统计来宾 boot/scratch 设备，虚拟 OVMF 变量使用独立临时副本，不视作实际盘；所有 boot/scratch 摘要启动前后一致。
- 默认/诊断启用/裁剪/正式父均从干净 checkout、分离 BUILD 执行 `all check` 后另行构建 `iso usb`；字节对照包含 ISO 主树、El Torito FAT、USB FAT、BIOS ISO、BIOS USB。工具是 Makefile 固定已校验的 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，重连时 GitHub Raw 失败原日志保留。正式重验仅复制已校验的相同固定脚本字节进空 BUILD，由 Makefile 再逐文件校验，不复制任何 obj/镜像。
- 实测 PE：默认与精确父的普通 PE 477,696 B、Live 1,020,928 B，逐段虚拟长度/文件长度均相同；启用普通 PE 479,232 B，Live 1,024,000 B，分别增加 1,536/3,072 B（额外实现及内嵌普通 PE），距 1,031,680 原限分别余 10,752/7,680 B。纯 Shell 工具裁剪 Live 891,904 B。详见 `pe-layout.log`。
- 默认与启用另各跑双固件原版 smoke，原版 smoke 自带临时 2 MiB 测试盘两次写入和还原；它与本增量严格零写的真实 Live 诊断窗口分开，不将 smoke 标为零写。
- 截图均为实际 framebuffer。在每种固件内身份、状态、终端响应和 I/O 验证证据见 JSON、QMP 和串口；未验证真机。测试脚本均外置，不进主仓。见 `audit-final.log`、`SHA256SUMS`、`reproduce.sh`。
