# 3A-1：启动期 2 MiB 恒等映射与按权限拆分

2026-12-22 UTC。主仓 `fbb32c444d674e4f2844b1f9376f789b4f01d20c`，受测独立提交 `b5e11fd82e2370a84767803d15ca2181b52d3ab6`；两者源码树同为 `4461a7d464ec337778fc13c8012354a5f79f8ce2`。

- Linux x86-64 容器，QEMU 10.0.13 Q35、TCG、单核，SeaBIOS/OVMF。干净构建、检查、双固件 smoke、真实 EDU MSI 均通过。
- 同一源码在 4608 MiB Live ISO 对比强制 4 KiB：SeaBIOS 使用的页表帧由 2,335 降至 36，OVMF 由 2,321 降至 46。两个固件均验证 4 GiB 以上有 1,280 个 2 MiB 页，映像权限、内存洞、保护页与固件映射保持正确。
- 正式矩阵 17 组 QMP 页表审计，另有双固件运行时 MMIO 拒绝覆盖专项与高内存 ECAM 读回。宿主 C ASan/UBSan 覆盖 87 个用例，包括 MTRR 合成缓存区间和边界；不把宿主合成案例算作硬件测试。
- 大页只用于已接纳、对齐且能确认缓存类型的连续内存；固件信息不足则用 4 KiB。不修改 MTRR，不支持 1 GiB 页、运行时晋升或大页替换。没有真机或 KVM 结论，不关闭 3A-1。

[Legacy 4608 MiB](bios-4608m.png) · [UEFI 4608 MiB](uefi-4608m.png) · [Legacy 4 KiB](bios-4k.png) · [UEFI 4 KiB](uefi-4k.png)

[完整日志与复测脚本](evidence.tar.xz)
