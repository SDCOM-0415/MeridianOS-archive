# 阶段 3A-1：Q35 上的只读 PCIe 扩展配置

2026-12-22 UTC。主仓 `0d345deb0709648d7922fec6f159ea3ead7d87b9`，受测集成源码树 `54b38e9e9dcf9c2467a286d556f4ab0c1dacab6b`；独立专项提交 `2aa0c6cc9284bb1d5dcc6ffc35737fa399d63c86`，树 `68a3352cc9ea818602d27b1dc5ef8a19ae9c927b`。构建脚本固定为 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。

- Debian 13 x86-64 云容器，QEMU 10.0.13 单核 TCG，OVMF/SeaBIOS，Clang/LLD 19.1.7、Rust 1.85.1。集成树干净构建、`make check`、ISO 构建及双固件 smoke 通过。
- Q35 的两种固件在 4608 MiB 测试中均只映射 3 个已核对的 4 KiB PCIe 配置页。QMP 对照扩展能力链及页表，配置数据在查询前后没有变化，原有枚举、键盘、串口、调度、读写恢复均通过。
- 独立专项验证重复 MCFG、PCIEXBAR 不匹配、RAM 范围冲突和不支持的 i440FX（包括注入 MCFG）：不建立 ECAM 映射，保留传统配置访问。非正常配置只在受控测试镜像或 QEMU 临时固件表中构造；没有改真实固件。
- `combined/` 有集成构建、宿主与 QMP 矩阵日志；`independent/` 是独立增量的完整日志、测试脚本和失败尝试。PNG 为真实 QEMU 输出。此增量不代表支持任意 PCIe 芯片组，也未启用 MSI/MSI-X、AER 处理或 ACS 隔离。3A-1 不关闭。

[Legacy 冲突回退](bios-ram-conflict-ext.png) · [UEFI 冲突回退](uefi-ram-conflict-ext.png)

[Legacy 扩展能力](bios-q35-high-ext.png) · [UEFI 扩展能力](uefi-q35-high-ext.png) · [日志与复测脚本](evidence.tar.gz)
