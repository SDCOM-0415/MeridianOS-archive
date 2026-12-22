# 3A-1：标准 PCI 能力链与 MSI/MSI-X 只读发现

2026-12-23（UTC+8）。独立检出基线 `5cb54d3bc5f92c28cc30f723a7101996b4205bb4`（树 `9c018a13d96f1f424766d56fbb497ba143b1147c`，对应 GitHub `fca9befb89b168f1b4a2564ad77311f4b1a48f86`）。受测本地提交 `4d4fc5555522ced1f62e92a1923cd2ae2b49eddc`，树 `9d370bb9e3d058bbebd6055d61609db27fe7f028`。主仓提交 eed520726b3719ba7d05ad0a7ffffdd23bb19958 与受测完整源码树一致。

**实测：Q35 桥后 01:00.0（8086:10d3）报告 MSI 1 条消息、MSI-X 5 个表项。** 这是设备声明的上限，不代表启用或投递了消息中断。标准配置寄存器走 CF8/CFC；QMP 在宿主侧独立读取物理配置窗口进行对照，不能视为内核已经支持 ECAM。

- [SeaBIOS 1024×768](bios-q35-caps.png) · [OVMF 1280×800](uefi-q35-caps.png)
- [四组来宾矩阵](matrix.log) · [宿主边界测试](host-final.log) · [交叉核验](final-audit.log) · [完整日志与复测脚本](pci-standard-validation.tar.gz)

## 结果

- Linux x86-64 容器，GCC 14.2、Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、Python/Pillow、QEMU 10.0.13 TCG（无 KVM）。默认模块、单核、256 MiB。仅使用临时启动盘和构建生成的 Virtio 标记盘副本，虚拟网卡无后端，未传入真实磁盘。工具按 Makefile 固定完整提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 从 raw 获取并校验。
- 干净检出重建 EFI、Legacy BIOS、测试盘、Live ISO 和 raw USB，`make check` 通过（包括 23 个 Python 用例）。两个固件 smoke 都通过：冷启动、复位、TTY 像素还原、PIT、键盘和串口、调度、Virtio 写后恢复、预期 #UD。另关闭五个可选模块重建 all/iso，通过。裁剪版和 ISO、USB 在本次只构建，未据此宣称可以启动。
- Q35 的两个固件分别枚举 10 个功能，i440FX 分别 9 个，均含桥后设备，逐项核对 QMP `query-pci` 地址及设备编号。Q35 再按 `info mtree -f` 识别宿主物理窗口，`xp /64wx` 独立读取各功能的 256 字节；链顺序、ID、偏移、消息上限都与 `pci caps` 相符。命令执行前后读取的配置逐字节未变。i440FX 不存在该物理窗口，只核对枚举与交互，不作寄存器级比对。四组 PS/2、COM1 输入结果相同，原 `pci` 格式与内容不变，随后 `sched`、`disk` 往返恢复及来宾主动关机均通过。`nic … has no peer` 是未接网卡后端的预期警告。
- 宿主链接产品 `pci.c`、`pci_caps.c`，仅替换端口，普通和 C 侧 ASan/UBSan 各 76,340 个请求通过（未开 LSan）。覆盖空表、无效起点及下一跳、最大 48 项和反向链、前后身份变化、循环、厂商项长度与交叉覆盖、重复单例、全部 MSI 控制字的 MMC/MME、四种 MSI 长度、全部 MSI-X 表大小、PBA 舍入、BIR 编号与同 BAR 冲突。失败时有效输出清零，未写 CFC，CF8 恢复。宿主 Shell 固定桩不提供真实总线，新命令由 QEMU 直接覆盖。
- 产物和日志：`clean-build.log`、`images.sha256`、`min-build.log`、`environment.log`、`smoke/`、`matrix/`；`build-01.log`、`probe-01/`、`host-01.log` 为提交前检查。本组构建及测试无失败轮次。工作区及工具路径统一脱敏；PNG 为 QMP 对实际显示设备无损截取。主仓未包含外部脚本或证据。
- 核对 AGENTS、存档 ACCEPTANCE、README、roadmap、design、decisions、bringup，更新 roadmap、design、bringup。没有新增架构决策或阶段验收，README 的待完成状态保留。限单核串行内核上下文、段 0、类型 0/1。未验证真机、VMware、KVM、热拔插；未知能力只查头部，不验证 BAR 类型、大小或所有权。未写入 MSI/MSI-X、未路由中断、不涉及驱动隔离，不关闭 S3-DEV 或 3A-1。

## 复测

从受测树干净检出，E 指解包目录，OUT 指独立临时输出目录，设置匹配的 OVMF_CODE/OVMF_VARS：

```sh
make --jobserver-style=pipe -j2 all check iso live-usb
bash "$E/host-check.sh"
python3 -B "$E/matrix.py" build "$OUT/matrix"
bash "$E/collect-smoke.sh" "$OUT/smoke" build
make --jobserver-style=pipe -j2 BUILD=build-min SHELL_TOOLS=0 SHELL_RAMFS=0 SHELL_FAT32=0 SHELL_LOCALE=0 INSTALLER=0 all iso
```
