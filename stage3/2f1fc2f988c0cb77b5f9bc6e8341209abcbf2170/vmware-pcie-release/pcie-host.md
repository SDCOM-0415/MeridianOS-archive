# 2026-12-29 · PCIe 宿主寄存器边界

主仓：`2f1fc2f988c0cb77b5f9bc6e8341209abcbf2170`；`pcie.c` SHA-256：`a1da1e1335aed8438ec433553abdb6c4612eeb6b37d35563213496c3092b5257`。Debian 13 x86-64 隔离容器。GCC 14.2.0 -O2 + UBSan，Clang 19.1.7 -Oz，均启用 -Wall -Wextra -Werror。仅宿主测试，不运行虚拟机、无硬件加速或图形界面。

命令：`sh run.sh /path/to/fixed fixed`（配套 `pcie_guard.c` 与脚本同目录）。

运行的是真实 MCFG 验证、PCI/PCIe 能力遍历、VMware 主桥与根端口筛选、映射准入及查询逻辑。仅临时副本中注入虚拟机 CPUID 匹配结果；ACPI 表、PCI 清单、寄存器读、页映射、引导记录有效性及日志接口为宿主夹具。未修改待测源树。32/0 是分别提供 32 个候选端口和不提供端口的模拟输入，**不是实机或 QEMU 的计数**，也不代表已测试 SATA 或磁盘。

两个编译器各通过 971 组：3 组旧故障对照，另以 RSDT/BIOS、XSDT/UEFI 分别执行 484 组。覆盖 Q35 正确上限、末页与 PCIEXBAR 失效，VMware 窗口与固件交叉、内存冲突、非指定设备、类型/版本所有四位组合，以及扩展读取前后类型同时在传统与 ECAM 镜像变化时拒绝并清空结果。只读调用没有提供写接口。

```text
root(v2,type4)=32/32 nonroot(v4,type0)=0 Q35_0xf0000000_admitted=0
PASS BIOS simulated ACPI+config, 484 setups, VM roots=32/0, 16x16 versions/types, live drift pre/post, Q35 last page 0xeffff000
PASS UEFI simulated ACPI+config, 484 setups, VM roots=32/0, 16x16 versions/types, live drift pre/post, Q35 last page 0xeffff000
PASS total setups=971; HOST SYNTHETIC ONLY
PASS fixed freestanding COFF: O2/Oz x AHCI=0/1 x EDU_MSI+RP_MSIX=0/1 (8 compiles)
```

未注入桩的原始 `pcie.c`（真实 CPUID 和 MMIO 辅助函数）另经 8 档 freestanding COFF 编译。原始日志 SHA-256：`42e7eb4bf9765207f67cfc09df60f043e8897ad18b7b0a722dae78db5ff0879d`。
