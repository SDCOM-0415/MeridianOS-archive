# Meridian OS · 3A-1 / S3-DEV：开机时只读核验 IOMMU 声明
主仓 `2083e559d5d7c6a3654c484b45087237b4e1188a` 的完整源代码树与独立测试对象完全相同。外层保留代表性实屏 PNG，压缩包保留日志、追踪和复测脚本。

本批只做 **启动时的准入判断**，没有编程重映射硬件，也没有实现 DMA 隔离。所有状态都显示 `isolation=none`。允许的是已有、可信的静态存储设备按原有约束使用物理地址；请求隔离的接口仍拒绝。不能据此宣称设备被沙箱隔离、总线主控已被强制撤销或整项 S3-DEV 已完成。

- 本次实测提交 `f8cd1bb16fa06d1d4b7475ad589166cee27e49c6`，树 `bfe4a940c31fe26ec58cf8b7fe5aa60baa591088`。
- 父提交 `4518cee63d878423a25a3292972035acfd7ac47d`，树 `307848c26f60524065bb031bf6dbbeb3996d3718`。记录的是独立检出、未叠加其他分支的源码。
- 环境：Debian 13 x86-64、QEMU 10.0.13、Q35、TCG，SeaBIOS/VBE 1024×768 和 OVMF/GOP 1280×800。固件摘要和工具版本见 `final/environment.log`。无 KVM、真机、外接盘、直通、迁移或热插拔验证。

## 如何判读

完整有效的 ACPI 表集中没有 DMAR/IVRS/VIOT 时，显示 `none-reported / unverified`，保留既有直连。这不是证明硬件不存在。找不到可信 ACPI 根、表结构超界、校验异常、声明冲突、仅识别到 IVRS/VIOT、无法确认寄存器状态或翻译已启用时，拒绝直接 DMA。报告 IVRS/VIOT 不代表已实现 AMD-Vi 或 virtio-iommu。

只在受限的 Q35 TCG 配置，检查 ACPI 表、DRHD、设备作用域、桥和地址窗口、APIC、物理内存范围及已有映射后，才可以只读访问固定页 `0xfed90000`。只接受稳定的 VER=0x10、GSTS=0 观察值为 `disabled`。即使此时允许直连，EDU MSI 与根端口 MSI-X 的可选演示也不能借此放开。一次开机快照不能推断运行中状态不变。

## 实测：启动、寄存器和存储

干净构建的三个配置均执行 `all check iso live-usb`，18 个产物的构建后摘要后来均复核相符；不是对两次构建逐字节相同的承诺。默认及双可选模块分别通过两条固件 smoke，共 4/4（冷启动、复位及预期的隔离 #UD 检查）。USB 镜像完成构建，未在本轮做实体 USB 启动。

另有 **46/46 次 QEMU 启动**，不计探索、早期原型及 smoke。每项均有 QMP、串口、跟踪、PNG 和 `*-proof.json`，用 `query-kvm` 核对 TCG，并在命令前后从 CR3 逐级读取真实来宾页表：

| 配置 | 两条固件各自的用例 | 通过 |
|---|---|---:|
| 默认 | 普通、Intel 48/39 位、AMD、畸形表、错误基址、无设备伪声明、重复 DMAR、DMAR+IVRS、VIOT、重复 MCFG、隐藏虚拟机标志、额外 ATSR、重复 MADT 退回 PIC、Live ISO Intel/普通 | 32 |
| EDU_MSI=1 RP_MSIX=1 | 普通、Intel、DMAR+IVRS、AMD。普通路径确认送达并释放，另外三种拒绝两种演示 | 8 |
| AHCI=0 SHELL_TOOLS=0 SHELL_LOCALE=0 INSTALLER=0 | 普通、Intel、畸形表。启动日志和页表仍生效，确认 `pci iommu` 命令已裁掉 | 6 |

- **10 次确认关闭的启动，共 40 次 VT-d 模型只读事件、0 次写入**。每次依次读取 32 位 VER、GSTS、GSTS、VER（偏移 0、0x1c、0x1c、0）。整个 46 次矩阵没有 VT-d 写入事件或 AMD-Vi MMIO 事件。24 次带 Intel 模型的启动另以监视器读取 VER/GSTS 为 0x10/0；监视器读数单列，不计入 40 次，独立读取的短窗口临时关闭相关事件。跟踪在来宾运行前打开，覆盖启动和命令，独立采样后重新打开；不据此宣称已在所有硬件证明绝对无写。
- **两类伪声明均拒绝**：① 表内长度错误或基址偏移一页，读寄存器前即拒绝，不建立 VT-d 映射；② 合法外形、固定基址、但没有实际控制器的合成 DMAR，两条固件各一次建立只读页并尝试核验 VER，未得到可信的版本，直接 DMA 仍被拒绝。这两例没有可产生事件的 VT-d 模型，零模型事件不等于没有发起探测。重复或混合声明在有真实 QEMU 模型时也拒绝，不映射、不读取。
- 12 次固定页映射，末级条目均为 `0x80000000fed90039`（内核只读、PWT+PCD、NX）；相邻两页均无映射。另 34 次固定页也未映射。此为 CPU 页权限检查，不是设备地址空间隔离。
- 18 次允许直连，28 次拒绝。42 个非 ISO 场景的临时 Virtio 测试盘在退出后均与初始盘逐字节相同，其中完整命令配置有 10 次执行 `disk` 写入、读回、对比和恢复。4 次 Live ISO 无测试盘；裁剪配置 6 次由 QMP 退出，不作来宾关机验收，其余 40 次均由来宾自行关机。拒绝时核对无存储 DMA 就绪标志；完整命令配置还验证 `disk` 拒绝提示、RAMFS 和调度仍可用。
- `no-ecam` 与 `pic` 是追加重复表来使相关路径失效，并非删除硬件；`non-tcg-id` 仍在 TCG 下运行，仅隐藏 hypervisor 标志。手工注入表不代表物理固件表现。
- 代表截图：`final/default/bios-intel-screen.png`（直连往返），`final/default/uefi-conflict-screen.png`（拒绝及 RAMFS），`final/both/bios-intel-screen.png`（直连允许、MSI/MSI-X 仍拒绝），`final/default/uefi-malformed-zh-CN.png`（简体提示）。所有 PNG 均来自实际 QEMU 扫描输出，未合成。

## 宿主模拟，不能计作固件实测

`tests/iommu.c` 使用实际解析代码、C 请求者检查和 Rust DMA 注册表，模拟固件、PCI、映射、寄存器和调度环境。普通与 C ASan/UBSan（关闭 LSan；Rust 对象未插桩）各跑同一组 231 个启动配置（允许 22、拒绝 209）及 2,130 种精确长度缓冲区（0 到 2,129 字节），不重复计数。覆盖无有效 ACPI 根、表预算、校验、边界、作用域、占用冲突、寄存器不稳定及 TES=1 等。**翻译已启用、确实无 ACPI 根只做过宿主模拟**，没有向真实或虚拟控制器写入以切换状态。所有隔离请求均拒绝。`logs/host-01.log` 是先前 221 例版本；以 `logs/host.log` 为准。

上批 FADT/MSI 策略、PCI、DMA、Virtio、AHCI 宿主回归另列 `logs/previous-02.log`；旧测试用只返回允许直连的夹具隔离新依赖，不替代本批 231 例和双固件验证。

## 初次失败及查证

1. 探索脚本曾假设 `-machine q35,acpi=off` 会得到完全无 ACPI 根的 SeaBIOS。该断言失败，原始截图 `candidate/bios-no-acpi-failure.png`、`logs/candidate.log` 和当时脚本 `scripts/candidate.py` 均保留。独立用 QMP 检查 EBDA/BIOS ROM 和物理表，三例 RSDP 均在 0xf52c0，RSDP、RSDT 及全部直接子表校验和均为 0：
   - 普通：RSDT 0xffe2386，FACP、APIC、HPET、MCFG、WAET。
   - acpi=off：SeaBIOS 后备 RSDT 0xfffe360，FACP、SSDT、APIC、HPET、MCFG。这仍是有效表集，不能拿来验收“缺失 ACPI 根”。
   - Intel：RSDT 0xffe23fe，在普通清单中另有 DMAR。详见 `final/rom/*-tables.json`。
2. 首轮旧 PCI I/O 宿主回归缺失 `os_iommu_query_v1` 测试替身而链接失败，保留 `logs/previous.log`、`tests/previous/io-host/check-io-01.sh`。补充 `direct-fixture.c` 后重跑通过，未为此更改内核。
3. 四次 smoke 均独立返回 0 后，汇总脚本的旧式 `tail -4` 多文件用法失败。保留 `logs/build-shell-tail.log`、各自退出码及改用 `tail -n 4` 后的输出。
4. `baseline/` 和 `dev/` 是父提交及其探索补丁 `dev.patch` 的早期观察，不属于最终矩阵；当时的跟踪包含监视器额外两次读取。未保存完整来宾内存、磁盘、固件二进制或宿主私有路径。

## 复核及复现

外层目录先执行 `sha256sum -c SHA256SUMS`。将 `evidence.tar.xz` 解压到空目录，进入该目录，使用 Python 3 + Pillow，勿使用 `-O`：

```sh
sha256sum -c CONTENTS.sha256
python3 -B scripts/audit.py
```

重新实测时，E 为解压后的绝对路径，O 为独立空输出目录；执行位置换到上述提交的干净源码根。按主仓要求装齐构建和 QEMU 工具，固件可用 `OVMF_CODE`、`OVMF_VARS` 指定；使用带 VT-d/AMD-Vi 跟踪事件的 QEMU、默认 SeaBIOS、无 KVM 的 TCG 测试环境。主仓 Makefile 钉住工具提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`；离线时可将同版本已核验的工具目录作为 build.sh 第二个参数。

```sh
set -eu
bash "$E/scripts/build.sh" "$O/final"
bash "$E/scripts/host.sh"
bash "$E/tests/previous/rp-policy.sh"
sh "$E/tests/previous/io-host/check-io.sh"
sh "$E/tests/previous/io-host/host.sh"
bash "$E/scripts/collect-smoke.sh" "$O/final/smoke-default" build/default
EDU_MSI=1 RP_MSIX=1 bash "$E/scripts/collect-smoke.sh" "$O/final/smoke-both" build/both
for v in default both minimal; do
  python3 -B "$E/scripts/matrix.py" "build/$v" "$O/final/$v"
  sha256sum -c "$O/final/$v.sha256"
done
python3 -B "$E/scripts/rom.py" build/default "$O/final/rom"
```

若单独复查错误假设，运行 `python3 -B "$E/scripts/candidate.py" build/default "$O/candidate" bios:no-acpi`，在本环境预期断言失败。父提交和早期探索对照则在两个独立父提交检出中分别运行 `make -j2 BUILD=build/baseline all`、应用 `dev.patch` 后运行 `make -j2 BUILD=build/dev all check`，再分别运行 `python3 -B "$E/scripts/baseline.py" build/对应目录 "$O/对应目录"`。上述脚本只使用临时虚拟设备，不适用于实盘或硬件直通。
