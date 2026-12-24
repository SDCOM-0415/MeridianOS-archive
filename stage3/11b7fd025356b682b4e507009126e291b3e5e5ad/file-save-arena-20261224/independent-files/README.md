# S3-VFS：RAMFS 双终端编辑与保存

2026-12-24 UTC，本地候选 `f499750af331e0469318dce7373a93c1b42eb658`，树 `1d33f347eb63cefa3ac1e13fa8fad3e3cca75b73`，父 `6701108d9072b9c3c9d250f65dd79422c19a5094`。按独立候选记账，不外推到其它提交。没有改公开 ABI、持久卷、权限、事件范围或容量上限，不勾选里程碑。

## 改动与实测范围

- 原来 `edit` 只保留文件名，另一 VT 或 VFS 可以拿走最后一槽。现在仅新文件草稿按打开顺序获得可用空位；`df` 计入已预留的空位但最多 32 项，`ls` 和 VFS 不显示未发布的新稿。两个草稿都有空位时可逆序保存。
- 已满时仍能编辑；`:wq` 报满保留草稿和次序，腾出的空位先给等待中的新稿。成功保存、`:q`、Ctrl+C 或重新打开对应终端时清理。编辑已有文件仍允许读原文，原有快照不变。编辑期间拒绝移动父目录和祖先，未限制无关目录。
- 仅可信串行维护终端和内核中的 RAMFS；不是线程阻塞等待、通用文件锁、字节范围锁、进程退出回收、跨卷同步或持久性保证。未做真机测试、远程 CI 或版本发布。

## 构建

Debian x86-64，Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2、NASM 2.16.03、GNU Make 4.4.1、Python 3.13.5。每个配置独立干净检出，`make tools` 复核固定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的 11 个文件。每档 `nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [开关] all check iso usb`，5 个宿主程序及 23 项 Python 通过，生成 ISO 和 raw USB。工具检查中的模拟加速器不作为实际启动。

| 配置 | 普通 PE / B | Live PE / B | 距 1,031,680 B 上限 |
| --- | ---: | ---: | ---: |
| 默认 | 476,672 | 1,018,880 | 12,800 |
| RAMFS_PAGES=1 | 479,744 | 1,024,512 | 7,168 |
| RAMFS_PAGES、LIVE_RESOURCES、CONFIG_LANGUAGE 三开 | 480,768 | 1,027,584 | 4,096 |

两档预编译与干净检出的 RAMFS 目标逐字节相同。维持同一组编译参数，复用编辑清理和名称互斥检查；相对父版，普通/分页 RAMFS COFF 文本分别 20,156→19,878、23,131→21,579 B，BSS 均增 16 B。早期只尝试预留即时空槽的编译草案未作为交付方案，因为应保留已满后重试的既有语义。文档检查覆盖 README、路线图、设计、阶段手册、决策记录，链接、标题与勾选不变。

## 宿主

外置校验器将生产 RAMFS、VFS、事件集合、定时器、模块注册表、模块表与物理页分配器联结；使用宿主调度/时钟替身、非活动硬件终端和 64 页独立内存池。C 夹具与内存层开 ASan/UBSan，模块表部分开 UBSan，Rust 未加 sanitizer，未开泄漏检测。内联和分页分别调用 `bash tests/host.sh src 0 targeted pre` 与 `bash tests/host.sh src 1 targeted pre`，另以 `bash tests/host.sh src 1 prior pre` 复跑已有分页测试。预提交源码与上列候选一致。

- 先建 31 项，VT1 编辑新文件，VT2 尝试另建、复制、移动祖先；复核准确错误、已有文件可改、目录/按偏移/顺序读快照仍可读。交换先后顺序，满 32 项时双稿均拒绝保存，通过删除及同卷替换腾槽，依次验证保存、取消、重置的让位行为。另查最大深度 31 层加一叶、页不足、无晚期页分配及回收。
- 每档 32,768 步独立参考对照（种子 `dece2417`），以 30 个固定条目、6 个候选名、2 个终端交错操作，核对内容、文件身份、版本、名额、页数。两档均拒绝抢用或超额新增 4,979 次，因满而保留草稿 3,335 次，保存 2,265 次，撤销/重置 3,883 次，VFS 成功新建 482 次。
- 关键摘录：`PASS RAMFS_PAGES=0 checks=720558 pages=64/64`；`PASS RAMFS_PAGES=1 checks=720820 pages=64/64`。既有分页回归包括 4,096 轮编辑/复制/释放及旧表前缀，分别 727,683 与 114 条检查通过，均归还 64/64 页。

## QEMU 双固件

10:42:38–10:46:57 UTC，SeaBIOS 与 OVMF，Q35、TCG、1 CPU、256 MiB、无网络。默认配置原版 `make smoke-bios`、`make smoke-uefi`（沿用上述版本和 epoch）通过：BIOS 冷启动/复位 1.126/41.399 秒；UEFI 冷启动/复位 4.526/7.064 秒。TTY 及目录切换、帧恢复、主动 #UD 诊断、专用临时 Virtio 往返写入并逐字节核对还原均正常。仅以下 Live 交互计为零写入。

外置 `bash tests/guest.sh w1 default/bios default/uefi enabled/bios enabled/uefi`。原版只读 ISO 与隔离临时盘，PS/2 Alt+F1/F2、串口 Ctrl+] 切换和 PS/2 Ctrl+C。VT1 保留第 32 槽、VT2 新稿遇满后保留，先保存 VT1，再由 VT1 删除一项，VT2 可重试。复核旧稿取消与替换、祖先移动、Ctrl+C 释放新槽后 `echo -o` 成功、清理后页数回到启动值。

| Live / 固件 | 实帧 | 可用 KiB 初 / 最低 / 末 | 启动介质与测试盘写 / flush |
| --- | --- | ---: | ---: |
| default / BIOS | 1024×768 | 255,884 / 255,884 / 255,884 | 0 / 0 |
| default / UEFI | 1280×800 | 207,664 / 207,664 / 207,664 | 0 / 0 |
| enabled / BIOS | 1024×768 | 255,908 / 255,892 / 255,908 | 0 / 0 |
| enabled / UEFI | 1280×800 | 207,688 / 207,672 / 207,688 | 0 / 0 |

六次均通过，原始启动记录与日志取摘要。两档各两种固件的实帧均检查为非空，保留本地，存档只列摘要。

关键串口摘录（默认档，按片段节选）：

```text
TTY2 OS:/> touch /loser
RAMFS full.
…
TTY2 OS:/> mv /p /moved
In use.
…
edit> :wq
RAMFS full.
edit> :p
draft-two
…
TTY2 OS:/> cat /later
draft-two
…
edit> ^C
Interrupted
…
TTY2 OS:/> echo -o accepted > /loser
Saved to RAMFS.
…
```

三开组合只验证构建和容量，未启动；raw USB 只验证生成，不记为本轮启动。全量原始记录及产物不入仓；仅留结论与 [SHA-256 清单](raw-sha256.tsv)。
