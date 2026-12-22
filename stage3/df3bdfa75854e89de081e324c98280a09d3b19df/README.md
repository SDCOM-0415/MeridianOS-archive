# 阶段 3A-1：内核虚拟映射与线程保护栈
- 日期：2026-12-22 UTC。主仓 `df3bdfa75854e89de081e324c98280a09d3b19df`，集成验收树 `ff33d5cf1efe2a93afa924e3d081eb5912bfee62` 与主仓提交精确一致。自动化构建工具固定为 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。
- 环境：Debian 13 x86-64 云容器，QEMU 10.0.13 q35/TCG（无 /dev/kvm）、1 vCPU、OVMF 4M、SeaBIOS 1.16.3，Clang/LLD 19.1.7、Rust 1.85.1，NASM 2.16.03。
- 原样源码验证：`make --jobserver-style=pipe -j3 all check iso`、`make smoke-uefi`、`make smoke-bios`、`make live-usb` 全部通过。双固件均从 ISO（4608 MiB）及 raw USB（256 MiB）冷启动并回收 4 个线程，空闲页数量恢复初值。ISO 截图：`uefi-iso.png`、`bios-iso.png`。
- 宿主：ASan/UBSan 运行 120,000 步映射分配、碎片、回退及回收测试。集成源码的独立探针镜像在每种固件实测 515 个非连续物理页、分配失败回滚、4 轮各 30 个线程退出和回收、3 个可抢占计算线程。每种固件的两侧保护页均产生预期 #PF，故意耗尽栈空间的试验在既有 #DF IST1 上明确停机。截图 `*-pass.png` / `*-lower-fault.png` 来自探针，不是发行镜像。
- `evidence.tar.gz` 包含集成运行记录及在本地源码提交 `1fdf0b814c168642f3cfb281ce04e925db37b2a4` 的独立测试、失败记录和复现源码（`independent/reproduce/`）；为节省空间，压缩包内只含文本/复现文件，本文列出的 PNG 单独上传。容器的内部绝对路径已经替换。
- 仅验证单核内核栈保护和有界虚拟窗口；没有用户态隔离、栈溢出恢复、Slab、通用 MMIO 地址空间或真机/KVM 结论。3A-1 保持未完成。
