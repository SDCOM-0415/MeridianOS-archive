# VMware 精简配置：EFI 交接及 BAR5 边界（宿主合成输入）

日期：2026-12-29（UTC+8）。基线：`83bb487b741d4a36c2ca4432c604448e6290985e`；修正源码对应本记录所属目录的主仓完整 SHA。容器 Linux x86-64 原生执行，GCC 14.2.0 -O2 + UBSan、Clang 19.1.7 -Oz，Rust 1.85.1。未使用虚拟机、KVM、真实 PCI、页表或磁盘。此处不是 VMware Workstation 实机验收，也不证明真实 AHCI 端口可读写。

## 复现

`h` 指向含 profile.c、flow.c 和以下三个脚本的同一存档仓夹具目录；`old` 和 `candidate` 是基线与修正版的干净主仓根目录。

```sh
(cd "$old" && bash "$h/run.sh" -DEXPECT_PREVIOUS)
(cd "$candidate" && bash "$h/run.sh")
(cd "$candidate" && bash "$h/flow.sh")
(cd "$candidate" && bash "$h/coff.sh" "$old/src/arch/x86_64/pci_io.c")
```

## 结果

- **基线不符合精确快照要求**：EFI 与当前七项均符合预期，但保持启动时快照项数为七，逐项模拟一个不同的 device ID（7 例），或改变 VGA BDF（1 例）。两编译器均复现 8 次错误接受。`-DEXPECT_PREVIOUS` 的 PASS 仅指成功复现，不是旧版满足要求。
- **修正后全部拒绝**。真实 `pci.c` 扫描并发布快照和拓扑，`pci_io.c` 复用 `os_pci_parent_v1` 按 BDF、厂商/设备及类别三元组拒绝不一致，再核对现场。配置到空总线 1 的 AGP 桥和未配置桥均通过；无需下游设备。仅允许 `00:10.0`、BAR5 特例 `[0xff818000,0xff819000)`。无 EFI 证明时高页拒绝，普通低地址路径按原规则工作。
- 每编译器 184 项：EFI 72，内存图 26，内核 75，Legacy 普通路径对照 3，快照失配 8。包括逆序、缺失/额外/重复、位置/读取错误、硬件标识、命令、BAR、头、固件图冲突和长度边界。
- 另每编译器 8 场景 54 项串测：实际 `efi_main`、`map.c`、PCI 启动快照、C HAL 与 Rust `pci_io.rs`。EFI 服务、CPUID 选择、端口寄存器、抢占锁和页映射回调为合成输入；交接边界以宿主回调代替真正进内核。重试最多 4 次，只取最终图，不在重试中重新访问 PCI 协议。失配时不得预留、绑定、扩展；第二页被拒；有效租约只调用专用映射一次，普通映射零次。
- Clang x86_64-pc-win32-coff 分别以 AHCI=0 / 1 编译 uefi.c 与 pci_io.c 通过；AHCI=0 的 pci_io.c 汇编输出与基线逐字相同。

## 关键输出及完整日志 SHA-256

| 项 | 关键输出（两编译器一致；COFF 仅 Clang） | SHA-256 |
| --- | --- | --- |
| 基线重现 | `firmware=72 map=26 kernel=75 legacy=3 snapshot_old_accepts=8` | `f058d8868b73150435fe58203e184114b7f1a0a21d8ee0717b02565e7da36d1d` |
| 修正回归 | `firmware=72 map=26 kernel=75 legacy=3 snapshot_rejects=8` | `56bf4419340e3fd1fd5133d8debc57c3cb2340750eaf625b8d4aea77cb272e7b` |
| 交接与租约 | `EFI-handoff+PCI-lease trials=8 checks=54 special_page=1 generic_pages=0` | `428378a4caf63eb496e0175a8c94d45e1f19294c224c27071ed1a845dce23947` |
| 条件编译 | `PASS AHCI=0 pci_io.c assembly identical to baseline` | `12a95febe16b5908ed9365a837da980e32401026b232c61139a84888f08132d6` |

基线、初始修正及整合源码中相同测试复跑输出一致（除上表注明的预期差异）。本组为无图形输出的宿主测试；启动截图另见实际来宾测试。
