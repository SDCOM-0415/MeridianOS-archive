# Meridian OS 3A-1：单核临时 MMIO 观察页
主仓 `b68fe32d1c8aa0539dcd1d5d080a0b5d62ee2db3` 的完整树与独立实测完全相同；本目录保留代表 PNG 和实际页表链，压缩包保留日志、追踪和复测脚本。

2026-12-23（UTC+08）。本次受测源码 `aefbbd4affc480167a5b5141fbb5b9785cb476ee`，树 `abcfb216b0eb424317819a862cb29fa887a2c906`；父提交 `d03d34d0b2389d5499363664235f823e603d891b`，父树 `6a300c7bf46136c2c05680fd9bd81b5ea31d0f93`。外层归档路径使用正式主仓 SHA；若发布时生成新提交，用树哈希及包内 `logs/source-check.log` 的 14 项逐文件校验值核对。完整日志、截图、页表路径及复现程序在 `evidence.tar.xz`，下文的子目录均相对解包目录。**仅验证只读观察页增量，不关闭 3A-1、S3-MEM、S3-DEV，也未实现 IOMMU 隔离。**

## 正式源码与原版镜像

- `guest/build.sh` 从无修改、无编译缓存的独立工作树构建默认、可选 EDU + 空根端口、精简三组。各执行 `make --jobserver-style=pipe -j2 all check iso live-usb`，包括 5 个宿主程序和 23 项 Python 测试；核对三组六类产物（18 项）哈希。工具取自已按 GitHub raw 完整 SHA 预取的 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 缓存，各组均经原 Makefile 的逐文件 SHA-256 检查。环境及配置见 `final/environment.log`，构建明细见 `final/build-*.log`。没有修改工具版本、触发远端 CI 或发版。
- Linux x86-64 容器，QEMU 10.0.13 / Q35 / 单核 TCG / 256 MiB，QMP 核实未启用 KVM。SeaBIOS VBE 1024×768 与 OVMF GOP 1280×800。每次独立临时系统盘、变量与测试盘，未连接网卡、宿主设备或真实磁盘。默认及双可选配置的 `smoke-uefi`、`smoke-bios` 共 4/4 通过，含冷启动、复位、页与小堆、PCI、PIT、PS/2、串口、双 VT、协作式调度、受控 Virtio 写读还原及预期 #UD 停机。详见 `final/smoke-*/`。
- `guest/matrix.py` 在原版镜像完成 **48/48** 组启动：默认 34、双可选 8、精简 6，包含 4 次 Live ISO。20 组允许可信直连，28 组阻止；每次到 TTY 后由 QMP 读取 CR3 指向的页表帧，检查临时高地址与物理恒等地址均无映射，检查适用的 APIC、ECAM 常驻映射，交互后重复核对。12 组接入真实的 QEMU VT-d 模型并读取 VER/GSTS/GSTS/VER，共 48 次读、0 次写；另 2 组只有合成 DMAR、没有设备模型，观察页也已释放且拒绝直连，不能把模型无事件解释成没有尝试读。其余 34 组未建立观察页。保留 PIC 回退、无 NX 退化、错误/冲突表、未准入 ECAM、AMD、启用 MSI/MSI-X 的空根端口与 EDU，包含普通盘 AHCI 探测、Virtio 写读恢复和阻止直连后的 RAMFS。精简构建由 QMP 退出，其他由来宾关机。
- `logs/disassembly.log` 核对三组内核的入口调用顺序及两处 `invlpg`。调度初始化只建立控制台及空闲线程，不启动存储驱动。IOMMU 在调度器之后、存储和内置模块之前完成。未初始化时直连默认拒绝。已有 PCI 配置、APIC 和 ECAM 路径不依赖临时映射，也不在撤销范围。正式启动时没有测试门、异常触发器或可由 Shell 创建映射的入口。

## 仅在外部副本执行的只读页表观察与故障对照

`guest/probe-build.py` 仅在独立副本中改动 `iommu.c` 以增加测试停点、校验和局部故障输入。正式与探针两组的 paging.c、mmio.rs、main.c、scheduler.c 的目标代码 .text 及文本段重定位记录一致，详见 `logs/probe-build.log`。QMP 只读来宾页表，不改页表或控制器，不用串口成功字符串代替页表核验。10/10 组专项通过，详见 `logs/probe-run.log` 和 `final/probe/*-proof.json`。

| 场景（各两种固件） | PTE 观察 | 结论 |
| --- | --- | --- |
| 正常状态 | 未映射 → `0x80000000fed90039` → 0 | 四次寄存器读；先撤销，之后允许直连，AHCI 探测和 Virtio 还原通过 |
| GSTS 两次不一致 | 同上 | 设备实际读 VER/GSTS/GSTS，仅在副本内对第二次返回的本地整数翻转一位；不写设备。撤销后报告未核实并拒绝 DMA，保留 TTY |
| 无 NX | 未映射 → `0xfed90039` → 0 | 不置保留位，仍为内核只读 UC；报告无执行保护 |
| 合成 DMAR 无设备 | 未映射 → `0x80000000fed90039` → 0 | VER 不可用，撤销后拒绝 DMA |
| 已撤销地址故意重读 | 借用时有页，触发后为 0 | 两次均为预期内核 #PF，错误码 0、CR2=`0xffff900002001000`，诊断后停机；这是负控，不是产品行为或恢复能力 |

观察地址前后保护页和 `0xfed90000` 恒等页始终为空；借用期间权限位为 supervisor、RO、PCD/PWT，硬件 A 位已置，D 位为 0。借用中拒绝嵌套使用和撤销，错误所有者、过期代次、越界、非整页和已有静态窗口均被拒绝。8 组未触发预期故障的专项均到达 TTY，每组另作 512 次只映射/撤销、不访问寄存器的循环。首用额外固定一页低地址页表，此后 4096 次复用无进一步页数下降。专项合计 30 次 VT-d 模型读取，0 次写入，和正式镜像结果分开统计。

## 宿主回归与局限

`host/host.sh` 的普通构建和 C ASan/UBSan（Rust 未插桩，LSan 关闭）均通过。每组在 NX 开/关两种模拟状态各执行 65,536 次映射/借用/撤销，一半回调报告失败。生产 Rust 管理器和 C 页表策略只替代 CR3 读取、失效指令和外部运行环境，用合成表测试 4 KiB/2 MiB 物理别名、反向冲突、错误页表根、PTE/PDE、缓存属性、保护页、低帧用尽、所有者及代次错误。另用真实固件解析器与 Rust MMIO、DMA 模块验证 232 组准入、2130 个精确长度输入。撤销失败时保留登记、阻止直连的路径为宿主模拟，未在真机制造此状态。

初稿的 `make all check` 及 6 次双固件定向启动保存在 `dev/` 与 `logs/dev-*.log`，初稿相对父提交的补丁见 `dev/changes.patch`。无意外失败，smoke 的 #UD 及两组专项的 #PF 是预期对照。原始 QMP 帧无损转存 PNG；最终 112 张及初稿 6 张，均非手绘。只替换日志内的私有路径前缀。已复核 README 的待完成状态、路线图、设计、决策补记及启动手册；未对通用驱动解绑、硬件隔离、并发多槽、SMP、KVM、真机或阶段关闭级压力作出结论。

## 复现

在受测提交的全新检出中执行，E 为解包路径，OUT 与 PROBE 为树外不同的新路径。预置匹配的 OVMF_CODE/OVMF_VARS。若已有同 SHA 的已校验源码工具缓存，可作为 build.sh 的第二个参数；省略时使用 Makefile 的固定 GitHub raw URL。

```sh
git diff --check HEAD^ HEAD
bash "$E/guest/build.sh" "$OUT"
bash "$E/host/host.sh"
bash "$E/guest/collect-smoke.sh" "$OUT/smoke-default" build/default
EDU_MSI=1 RP_MSIX=1 bash "$E/guest/collect-smoke.sh" "$OUT/smoke-both" build/both
for variant in default both minimal; do
  python3 -B "$E/guest/matrix.py" "build/$variant" "$OUT/$variant"
done
python3 -B "$E/guest/probe-build.py" "$PROBE"
python3 -B "$E/guest/probe-run.py" "$PROBE" "$OUT/probe"
(cd "$E" && sha256sum --quiet -c CONTENTS.sha256 && python3 -B guest/audit.py)
```
