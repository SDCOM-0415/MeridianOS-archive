# Meridian OS 3A-1：受控 Q35 的 EDU 离线域规划
主仓 `237ca45ebfa9744093399641e01cba2a76ad4a43`，集成树 `e9763066cd838f1992dd1187c187705d2928339a`，合入早期 ELF 和 PARTUUID。集成默认／启用版干净 all/check/ISO、默认双链 smoke，以及双固件离线布局与不支持的拓扑共四组专项通过。QMP 每组 20 次 VT-d 只读、零写。以下专项完整矩阵与外层截图归属独立测试树。

2026-12-23（UTC+08）。实测源码 `9c3044b3c8845180d7e1c26bf9c7d9e9f7d5fb43`，树 `5e46ea38a3b9ec8fa7582894590218962c81127c`；父提交 `31d0b7574ceeae1ca331552a3fcb9d06f6d4e291`，父树 `abcfb216b0eb424317819a862cb29fa887a2c906`。外层存档使用正式主仓提交；若发布时提交对象改变，按树及 `notes/hashes.log` 的 11 个文件核对。完整证据在 `evidence.tar.xz`，下文目录均相对解包路径。

**只验证离线布局。** `EDU_VTD_PLAN=1` 默认关闭。固件、PCI 配置、VT-d 状态来自实际 QEMU 设备模型；拟议上下文及两张数据页只在内核临时内存中存在，未把根指针交给 VT-d，未向 EDU 提交任何传输。没有执行控制器接管、转换缓存失效、启用、停用或映射故障恢复。DMA v1 的隔离申请仍被拒绝。所有启动仍显示 `isolation=none`。未关闭 S3-DEV、3A-1 或完整阶段。

## 正式构建与对照

Linux x86-64 容器，QEMU 10.0.13、Q35、单核 TCG、256 MiB；SeaBIOS/VBE 1024×768 和 OVMF/GOP 1280×800。QMP 确认 KVM 未启用。每次使用独立的临时测试盘和固件变量，不挂网卡、宿主块设备或直通设备。工具链见 `build/environment.log`，构建脚本和标准测试使用按 GitHub raw 固定提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 预取并由原 Makefile 逐文件复验的缓存。未更新工具或发版。

- 从干净工作树构建默认、开启规划、规划加两个可选消息中断模块且裁剪 AHCI 三组，各执行 `make -j2 --jobserver-style=pipe all check iso live-usb`，每组含 23 项 Python 测试和既有宿主程序，三组六类镜像或测试盘的 18 个散列均重新核对。非法开关值、关闭 Shell 工具且开启规划，均按预期拒绝。默认与开启规划的 `smoke-uefi`、`smoke-bios` 共 4/4 通过，覆盖冷启动、重启、PS/2 与串口、VT 恢复、内存、调度、Virtio 写读还原及预期 #UD 停机。
- `scripts/compare.py` 使用上一批同树干净构建（源码 `aefbbd4affc480167a5b5141fbb5b9785cb476ee`，树等于本次父树）。默认普通 EFI 的 239,315 字节及 Live EFI 的 253,623 字节 **.text 逐字节一致**。当前与基线普通 EFI 和 Legacy BIOS 整镜仅 CodeView 调试标识不同；Live EFI 仅断言可执行段相同。不能说整镜哈希相同。默认构建不含规划对象或诊断字符串。已核查 HAL 导入、变更边界、README、路线图、设计、启动手册及未改变的决策记录；原验收勾选保持不变。
- `scripts/matrix.py` 正式未插桩镜像 44/44 组通过，均由来宾正常关机，含 6 组只挂 Live ISO 的启动。访存跟踪、实际截屏、完整串口、QMP 日志和每组 `proof.json` 在 `guests/{default,plan,combined}/`。截图来自 QMP 的 PPM 无损转存，不是示意图。

| 配置 | 启动 | 离线草案 | VT-d 模型读 / 写 | Virtio 写读还原 | AHCI 磁盘识别 | 临时盘内容不变 | 禁止直接 DMA |
|---|---:|---:|---:|---:|---:|---:|---:|
| 默认 | 12 | 0 | 32 / 0 | 8 | 8 | 10 | 2 |
| 规划 | 26 | 8 | 296 / 0 | 16 | 16 | 22 | 6 |
| 规划、EDU MSI、根端口 MSI-X、无 AHCI 驱动 | 6 | 2 | 80 / 0 | 6 | 0 | 6 | 0 |
| 合计 | 44 | 10 | 408 / 0 | 30 | 24 | 38 | 8 |

默认与规划有 12 对同配置对照，两种固件各 6 对。每对的存储诊断、磁盘命令结果、PCI 设备清单、临时盘哈希和适用的控制器寄存器复核均一致。对启用 PCI 配置跟踪的 8 对，首次 VT-d 读取后的 PCI 配置写序列也相同，只有原存储驱动的写操作，未见写 EDU 配置。**零写专指 VT-d 寄存器**，不是说整个系统无 I/O。Virtio 仅对带标记的临时盘 LBA 2 写读和还原；AHCI 这里只验证探测与控制器接管行为，未验证安装。38 组有测试盘的正式启动结束时，测试盘仍逐字节匹配原始样本。

- 正常启用 VT-d 模型、但未开启规划时只读 VER/GSTS/GSTS/VER，共 4 次。开启规划且能力与复位状态匹配时，48 位带中断重映射能力为 20 次，39 位且 `intremap=off` 为 18 次，差别是两次 IRTA 读取，与页表层数本身无关。不支持的缓存模式或可扩展模式为 6 次。未核实平台、冲突表、无重映射器、IVRS 为 0 次。未见重映射根指针设置、转换启用、转换访问或故障事件。QMP 在命令后单独读取模型状态时只短暂关闭读事件，不关闭写事件，独立读数不并入上表。
- 所有成功的草案都在观察页撤销后才生成。校验临时高地址及物理恒等地址无映射，使用 QMP 的实际根设备清单和 PCI 配置跟踪逐一复核 256 个根总线位置及主控标志。在测试的硬盘启动中，SeaBIOS 只见 AHCI 功能 `00fa` 开启主控；OVMF 在全部 7 个 PCI 功能均开启主控。主控位不证明有请求正在执行，也不证明设备静止。单 DRHD 同时覆盖启动盘，不能据此开启仅含 EDU 的布局。
- 拒绝情况：没有 DMAR 时不规划，保持可信直连的原兼容策略；IVRS、重映射器声明冲突、隐藏 TCG 身份均不规划且禁止存储接管，仍可用 TTY/RAMFS。`unsupported-route` 覆盖 EDU 缺失、错误插槽、额外桥；`unsupported-profile` 覆盖缓存和可扩展模式。原直连规则独立于可选规划，规划拒绝不代表原直连必然拒绝。

## 独立诊断镜像与宿主模型

`scripts/overlay.py` 仅给树外副本的 `vtd_plan.c` 增加三个观察停点，不改设备状态或返回值。相关 6 个未插桩目标的 .text 与正式规划镜像一致。QMP 在构造后、擦除后各检查整个临时段，记录字节散列和非零字位置。每份草案只含 RID `0028`、域 1，两张互斥方向的 4 KiB 数据页（`0x0fe01000` 只读，`0x0fe03000` 只写），中间一页及其他上下文均空。擦除后所有字节均零，整段归还后空闲页数恢复。未把客体 RAM 转储存档。4/4 诊断启动共 76 次 VT-d 读、0 写，均完成正常 AHCI 识别与 Virtio 还原。**这些数据不计入正式 44 组。**

| 启动 | 层数 | 空闲页：分配前 → 使用中 → 回收后 |
|---|---:|---|
| SeaBIOS / 39 | 3 | 64,413 → 64,406 → 64,413 |
| SeaBIOS / 48 | 4 | 64,413 → 64,405 → 64,413 |
| OVMF / 39 | 3 | 52,437 → 52,430 → 52,437 |
| OVMF / 48 | 4 | 52,437 → 52,429 → 52,437 |

`host/run.sh` 使用实际 C 规划、准入判断、Rust MMIO 和 DMA v1；仅模拟已规范化的固件清单、寄存器、配置空间、页分配和抢占接口，不向硬件发起请求。普通与 C ASan/UBSan（Rust 未插桩，LSan 关闭）各验证 835 个场景，16 个接受、819 个拒绝。每种层数分别由独立软件遍历 65,536 个请求者和 EDU 默认 28 位范围内 65,536 个 4 KiB 页。覆盖以下拒绝分支：

- `unavailable`：未知或缺失清单、冲突、IVRS/VIOT、范围或作用域不符、清单不完整、无法映射或撤销、抢占保护失败、版本不符、任意单个 GSTS 位非零（含已开启转换）。
- `nonreset`：RTADDR、CCMD、IQA、IRTA、IOTLB 或 FSTS 非零；`unsupported-profile`：CAP/ECAP 单比特偏差及不支持的组合。
- `unsupported-route`：父级不明、桥或非根总线、重复/越界清单、EDU 身份与配置不符、空位额外功能、配置身份或主控复核不一致。
- `no-memory`、`invalid-layout`、`release-failed`：分配失败、无效范围/对齐或整段不能归还时不公布草案；校验前后哨兵、擦除和精确释放。未在真实硬件上设置活动转换或制造失效故障。

## 初次失败与复现

初稿见 `notes/dev1.patch`、`notes/dev2.patch`（相对父树），`build/dev*.log`、`guests/dev*/` 以及 `notes/dev*.log`。两次均以 `make -j2 BUILD=build/dev EDU_VTD_PLAN=1 all check iso` 构建并用 `scripts/observe.py` 启动双固件。首次误将 ICH9 的多功能头限定在 1f.0，1f.2 和 1f.3 也带此位，导致两次拒绝；修正后双固件通过。另有四次采集器预跑在等待串口前截取旧字符串导致断言失败，QEMU 画面和串口有预期回显，已保留 `scripts/preview.py`、`guests/preview/`、`notes/preview.log`。修正采集顺序后四次预检及正式矩阵通过。上述不计入正式统计。独立的 `scripts/capability.sh` 仅在不接磁盘且暂停的 QEMU 中以监视器读取复位配置。日志替换了本地私有路径前缀。未验证真实硬件、KVM、SMP、热插拔、其他平台或真实 DMA 隔离。

在受测的干净检出中使用以下命令。E 为解包路径；OUT 为独立输出目录；PROBE 为尚不存在的树外目录；PARENT 是已构建 `build/default` 的干净父树。准备匹配的 OVMF_CODE/OVMF_VARS 和 Pillow。若已有固定 SHA 的源工具缓存，可作为 build.sh 第二参数传入。

```sh
bash "$E/scripts/build.sh" "$OUT/build"
bash "$E/host/run.sh"
bash "$E/scripts/collect-smoke.sh" "$OUT/smoke-default" build/default
EDU_VTD_PLAN=1 bash "$E/scripts/collect-smoke.sh" "$OUT/smoke-plan" build/plan
for v in default plan combined; do
  python3 -B "$E/scripts/matrix.py" "build/$v" "$OUT/$v"
done
python3 -B "$E/scripts/overlay.py" "$PROBE"
python3 -B "$E/scripts/matrix.py" "$PROBE/build/probe" "$OUT/probe"
python3 -B "$E/scripts/compare.py" "$PARENT"
(cd "$E" && sha256sum --quiet -c CONTENTS.sha256 && python3 -B scripts/audit.py)
```

