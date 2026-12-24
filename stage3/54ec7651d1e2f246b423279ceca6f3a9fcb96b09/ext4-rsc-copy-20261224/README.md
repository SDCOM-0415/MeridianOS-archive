审阅提交 [`54ec765`](https://github.com/KSL-SERVER/MeridianOS/commit/54ec7651d1e2f246b423279ceca6f3a9fcb96b09) 与下述测试源码树完全一致。主仓 main 未改、未触发 CI、未发版。

# 3A-3：核对指定 ext4 资料分区上的 TTY 资源副本

2026-12-24 UTC。候选 `e4a1f3642064735752641af08aa5dfd4d197b28a`，树 `b21b57e89e74f55e0af8b28576ab6ecf2348bf22`，父 `571f9048b849218b23223057e8ac4e94e74306ac`（与审阅基线 `14b18ed3ae9a328b0030e63e2c5c42af4c3d7e4f` 同树）。仅本项；S3-BOOT、S3-VFS 和 3A 未结项。

## 范围与结论

默认关闭。Live 的可信内核客户借用完整 ext4 v1 表，显式给出 PARTUUID 和 FS UUID，核对固定路径 `/usr/share/meridian/MERIDIAN.RSC`。本次文件 37,978 B，单连续已初始化 extent，10 个 4 KiB 块，末块只比 1,114 B。目录为 0755、文件为 0444，均 0:0。参考内容只来自本次 Live 已逐字节核对的启动介质副本。一次分区访问内比对正文，前后复核路径、分配、完整目标 inode、超级块、分区和设备；成功仅表示**本次看到的内容一致**。不返回数据，不在启动时自动检查，不代用或加载盘上资源，不提供 Shell 命令、通用长文件读取、挂载、执行或授权。一般 VFS 仍限 1,024 B，已有大块资料接口仍限 8,192 B。

**限制实测**：正文读完后仅改已比较的数据且不改元数据，第二遍元数据检查不能发现，仍会返回一致。这不是原子快照或来源认证。更改目标代次、mtime、超级块、目录名、权限或分配则拒绝。

## 构建

Linux x86-64 隔离容器，UTC/C，Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2.0、GNU Make 4.4.1、NASM 2.16.03。离线已有固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，由原 Makefile 核对逐文件摘要。两个干净目录：

```sh
nice -n19 make -j1 tools
nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb
nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 LIVE_RESOURCES=1 EXT4_RSC_CHECK=1 all check iso usb root-layout
```

两组均通过 5 个宿主测试程序和 23 项 Python 测试；另验 6 个应拒开关组合和 4 个允许组合。默认 Live 1,020,416 B，启用 1,026,560 B，距上限分别余 11,264 / 5,120 B；安装用普通 PE 477,696 B，开关前后普通 PE 与 BIOS 逐字节相同。与父树比较，默认普通 PE 和 BIOS 仅 8 B RSDS 标识不同；默认 Live 的 20 B 差异是两处 RSDS 和内嵌 PE 校验。无新增默认功能裁剪。

## 宿主与失败记录

外置合成器按单块组、无日志、metadata_csum 布局独立计算 CRC32C，87 种变体；不是 mke2fs、fsck、真实安装或真机验证。外置调用方使用实际模块注册、GPT 与 ext4 解析、Live 表和内存传输替身。Rust 为 no_std 优化对象；C 用 GCC ASan/UBSan（关闭泄漏和全局变量插桩）。宿主命令为 `python3 -B fixture.py MERIDIAN.RSC`、`bash host.sh final`，另以原始分区文件复核两种容量。

- 主矩阵共 222 次显式调用（含预期拒绝），另测预载失败无磁盘访问。单次相符时 15 次 GPT、60 次分区块转移（含 10 个正文块），分别逐次注入 I/O 错误，均无成功结论。十块首、中、末 30 处翻位均被拒，EOF 之后填充变更不影响结果。
- 检查缺块、越界、空洞、未初始化与多 extent、错长度、链接、权限、属主、CRC、重复 UUID、回调缺失或重复、设备身份变化、停用再启和旧 1,024 / 8,192 B 路径。五个分区按顺序读取正文块数为 10/10/0/0/0。
- 早期候选基于 `da72edd`。首次构建 E0583：Rust 子模块路径放错，改用相邻文件。宿主首轮将目录项改为符号链接却未同步父目录链接数，实际先报 CORRUPT（4），期望 UNSUPPORTED（2）；保留坏计数负例，修正单独的类型夹具。未降低产品检查。共享遍历试稿改变普通 PE 代码布局，最终改为独立的固定路径核对，复用原解析原语。

## 双固件实测

QEMU Q35 TCG，1 CPU、256 MiB、无网络。原样启用 ISO 没有自动调用方。独立探针 ISO 在相同源树上仅替换 Live main 对象，串行初始化后调用真实模块表，不加 Shell 命令。存储、模块服务、预载和 ext4 对象除 COFF 时间戳字段外相同。外置验证命令（名称仅标明本次运行，不提供验证包）：

```text
make -j1 -f Makefile -f probe.mk VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 LIVE_RESOURCES=1 EXT4_RSC_CHECK=1 iso
guest.sh frozen final/bios/virtio final/uefi/virtio probe/bios/virtio probe/uefi/virtio probe/bios/ahci probe/uefi/ahci
guest-ahci.sh second probe/bios/ahci probe/uefi/ahci
```

ISO 后端设 `readonly=on`，由 `ide-cd` 引导，数据为单独一份 0444 合成盘副本和 `snapshot=on` 私有覆盖层；向客机呈现可写设备，并非硬件只读。每台独立启停，OVMF 使用私有变量副本。QMP 对 ISO 和资料盘在启动前、进入提示符、命令结束后三次检查，写入字节、写操作和 flush 均为 0；ISO、源夹具和每次新副本首尾 SHA-256 不变。首次 AHCI 失败只到第二次检查，未执行命令。

- 原样启用 ISO：SeaBIOS、OVMF 各一次 legacy Virtio，资料盘仅读 2 次、共 1,024 B；没有探针日志。
- 探针 ISO：双固件分别通过 legacy Virtio 64 MiB 与 AHCI 128 MiB，共四次。每次资料盘 374 次读、共 1,870,336 B（整组，非一次核对）。八次分区状态/文件系统状态依次为 `0/0` 一致、`0/13` 末字节不同、`0/8` 可执行权限拒绝、`0/13` 少一字节、`0/7` 名称不符、`0/9` FS UUID 错、`2/6` PARTUUID 不存在（分区失败，文件系统状态非成功占位）、`0/0` 再次一致。随后旧入口拒绝并清空报告，释放引用。
- 额外失败：首轮第五台 AHCI 64 MiB SeaBIOS 识别 131,072 扇区，但未达到已有的 128 MiB 准入门槛，核对返回 `5/14`，资料盘零读。立即停测，未启动原第六台 AHCI 64 MiB OVMF。另制 128 MiB 合成外盘，修正保护 MBR、主备 GPT 位置与 CRC；核对分区表项、标识和五个分区各 2 MiB 内容逐字节不变。原探针 ISO、驱动和门槛未改，单独执行上述两次补测。总计实际启动 7 次，6 通过、1 失败。
- 通过的六次均见预载与 TTY1，`version`、`hostname`、`df` 正常，RAMFS 0/32，未新增磁盘 I/O。四次探针均以 QMP 直接截 PNG 并实际目检，SeaBIOS 1024×768、OVMF 1280×800，屏上为正常提示和上述结果；具体核对状态在独立内核串口，不在 TTY。相同固件的两次一致画面摘要相同。截图仅本地核对。

```text
RSC v1: media copy verified; font+locale bytes=37978
XRSC PASS 8 + legacy 1024 reject cleared + released
RAMFS /  0/32 slots used; 1024 bytes/file; volatile
```

[产物和输入摘要](inputs.tsv) · [客机统计](guests.tsv) · [原始记录摘要与结论](logs.tsv)。本项未运行普通硬盘启动、USB 启动、实际安装或其他可选功能叠加组合。
