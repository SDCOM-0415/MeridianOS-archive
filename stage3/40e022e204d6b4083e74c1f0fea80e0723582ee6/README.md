# 阶段 3A-1：QEMU EDU 的可选单消息 MSI

2026-12-22 UTC。主仓 `40e022e204d6b4083e74c1f0fea80e0723582ee6`，实际集成受测树 `7de65f06c1c04ba41ef69d9227b83066922984bd`。独立专项受测提交 `46ae5d8c9ad6360d3812fd16453667e8f536c165`、树 `bd85bf5789451711b7702960a9cfcdfb3147a832`。仅在文档冲突处手动保留此前 PE 页权限说明，集成包含页权限增量。构建工具固定在 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。

- Debian 13 x86-64 容器，Clang/LLD 19.1.7、Rust 1.85.1，QEMU 10.0.13 Q35 TCG、单 BSP、OVMF/SeaBIOS。集成树默认和 `EDU_MSI=1` 均通过干净 `make all check iso`；默认两固件 smoke 通过。
- 集成镜像两固件分别从磁盘与 ISO 验证实际设备触发、MSI 投递、LAPIC 接收、设备应答、EOI、回收和原始配置恢复；PIC 两固件均拒绝接管且不写 EDU 配置。直览 PNG 来自集成磁盘镜像的实测。
- 独立受测树两配置各通过双固件 smoke。18 组常规、2 组默认关闭和 2 组临时诊断镜像均通过，非插桩镜像共 82 次真实投递。受控诊断回滚了失败的配置写入，并验证 IRR/ISR 期间不回收，EOI 后可回收。宿主验证额外 10 万次绑定循环及错误路径。
- `evidence.tar.xz` 含独立专项复测脚本、失败记录和集成日志。默认关闭，启用后只支持受控 QEMU EDU 单消息，不改存储路径。未实现通用 MSI/MSI-X、IOMMU 中断重映射、热拔插、SMP 或真机。不将整个 3A-1 标记完成。

[SeaBIOS 实际画面](bios-edu-screen.png) · [OVMF 实际画面](uefi-edu-screen.png) · [日志和复测脚本](evidence.tar.xz)
