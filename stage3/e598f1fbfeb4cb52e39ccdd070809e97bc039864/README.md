# S3-DEV 可选 AHCI 控制器与 ATA 端口状态

- 精确主仓 SHA/树与正式父见 `source.txt`，源补丁 `ahci-state-exact.patch`。选项 `AHCI_STATE_DIAG=1` 独立选择，需 AHCI 和维护 Shell 工具，默认关闭且不同时启用 Virtio 诊断。未改驱动探测/绑定、IRQ、DMA、安装、IO 策略或默认输出。S3-DEV 里程碑保持未完成。
- 只读取驱动生命周期缓存。Q35 的 ATAPI 光盘不是 ATA 记录；`none-recorded` 不证明物理无盘，`unobserved`、`not-surveyed`及`unconfirmed` 不猜失败细因。`online` 只表示已接受 IDENTIFY 后未停用，`online-no-flush` 不代表硬件只读。状态不授权请求、不改变磁盘用途，也不是实时健康检查；既有 BAR 字段不变，无新增地址、容量、序列或型号。此轮只测 QEMU，不宣称真实 VMware 已复验。
- 外置宿主夹具链接精确 C getter，除 IOMMU 状态缓存替身外没有可调用的 PCI/MMIO/ATA API。29 项涉及四控制器、槽位上限、错误 BDF、端口 31 位界及阶段；故意用不可读的虚拟寄存器指针，证明 getter 不解引用。非法选项及缺 AHCI/SHELL_TOOLS 的三项 Makefile 拒绝亦记录。
- 第一次 64 MiB EIO 测试在旧 AHCI 存储容量门槛前拒绝（设备 IDENTIFY 仍 online，因此未报 总线 I/O 错误），失败日志和真图保留。正式在独立 128 MiB 零填充虚拟盘对既有 `disk partuuid` 只读 LBA1 启用 blkdebug EIO，记录正常普通读与故障之间积极区别；仍保留 64 MiB 在线但普通 GPT 入口拒绝的反例。没有生产触发器、真盘和任意写路径。
- 正式启用态双固件分别覆盖 ATAPI 无 ATA、已验证在线、64 MiB 仅识盘、128 MiB 正常 GPT 空盘、128 MiB EIO 异常停用、VIOT 原策略跳过与库存溢出。每种状态使用 COM1 和 PS/2 发出两次新状态查询。单独在查询前后校验完整记录的读/写/flush/失败计数相同，允许旧 `disk partuuid` 独立窗口产生先前就存在的读取和错误。各 Live/合成盘 SHA 不变、零盘写/flush。
- 采用 Q35、1 BSP、TCG、SeaBIOS/OVMF；真实未插桩 ISO/USB。默认和启用双系原版 smoke 分开，原版 smoke 自带临时 Virtio 测试盘写入和还原，不把该验证称作零盘写。默认 ISO 上真实 `pci tree` 与 `help pci` 和正式父逐字节对照，裁剪只用 `AHCI=0`（Shell 是否可见、原 PCI 树仍分别验证）。
- 四套 clean `all check` 和单独 `iso usb`（默认、仅启用 AHCI 诊断、仅裁剪 AHCI、正式父）。默认普通 477,696 B、Live 1,020,928 B，与正式父逐段长度一致且 .text 实际逐字节相同（全 PE 摘要不保证一致），距 1,031,680 B 原限 10,752 B；启用普通增加 1,536 B、Live 增加 3,072 B（含内嵌普通 PE），余 7,680 B；裁剪 Live 986,112 B。链接中启用仅加入 AHCI，不打开 Virtio 诊断。
- 固定工具快照 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，空 BUILD 只复制原已校验脚本，Make 再逐文件校验，不继承任何产物。脚本、日志、失败截图和真图均外置；没有镜像/缓存/凭据。见 `reproduce.sh`、`audit-final.log` 和 `SHA256SUMS`。
