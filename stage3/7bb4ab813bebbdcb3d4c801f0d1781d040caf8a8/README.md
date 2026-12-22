# Meridian OS 3A-1 · 内核 PE 页权限

**结论：受测 x86-64、QEMU Q35、单核 TCG 范围通过。** 本次只拆分内核已加载 PE 的页权限，保留双侧保护页。没有勾选完整 S3-MEM、S3-SEC 或阶段 3。

- 日期：2026-12-22 UTC（北京时间 12 月 23 日）。独立干净检出，测试提交 `ed3902e3ef0fb8afdca41ce86daf83b79bed3cab`，源码树 `03e48cff53dc9420a8ec1b03ea609e243e570a6e`。基线树 `54b38e9e9dcf9c2467a286d556f4ab0c1dacab6b`。主仓发布提交 7bb4ab813bebbdcb3d4c801f0d1781d040caf8a8 的完整树与受测树一致。PNG 直览见本页，压缩包含日志与脚本。
- 环境：Linux x86-64 容器，Clang/LLD 19.1.7，Rust 1.85.1，GCC 14.2，NASM 2.16.03，QEMU 10.0.13，SeaBIOS、OVMF 4M，双串口、QMP、无网络、仅临时镜像或只读 ISO。无 KVM，实际加速方式由 QMP 确认。锁定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，沿用 Makefile 下载及校验。
- 默认配置 `make --jobserver-style=pipe -j2 all check iso live-usb` 通过。官方 smoke 两链分别执行并通过，包含显式触发的预期 #UD 停止用例；它不属于下列页权限审计。普通构建与 Live 的 EFI、Legacy、USB、ISO、测试盘哈希见 `validation/artifacts.sha256`。
- 宿主 GCC ASan/UBSan 71 组通过（未运行 LSan），覆盖首个 4 KiB 页内全部 4,096 种 DOS 偏移、PE 范围、原始长度与零填充、无效权限/重叠/间隙/越界、重定位、32 MiB 边界、UEFI 额外尾页、无 NX、守卫边界、重复映射及各级页表分配失败。无效输入返回失败，不发布部分节布局。未对运行中的客体注入恶意映像或执行破坏性探测。

## QEMU 实际页表与寄存器读回

`audit.py` 在客体 TTY 停稳后通过 QMP 暂停 CPU，读取 CR0、CR3 和 EFER，从 CR3 起逐项遍历四级页表。用磁盘 PE 原始节表、链接映射和实载基址推导预期权限，核实每个映像页只有其恒等映射、不存在可写别名，两个启动栈保护页均不映射，空闲线程的 4 页栈两侧也不映射。比对 RAM、页表本身、帧缓冲、APIC 和高半区实际叶项；根据 UEFI 运行时内存描述符独立区分固件代码。每组目录含寄存器、`result.json`、全部叶项合并区间 `leaf-ranges.tsv`（仅屏蔽 Accessed、Dirty 位）、双串口和实际截屏。未读取负载内存内容来推测执行结果。

| 场景 | SeaBIOS / OVMF 已映射叶项 | 映像已映射页（其中只读） | 客体结果 |
|---|---:|---:|---|
| 普通，256 MiB | 66,020 / 56,149 | 1,311（73） | WP=1，NX=1 |
| `-cpu qemu64,-nx`，256 MiB | 66,020 / 56,149 | 1,311（73） | WP=1，NX=0，明确报告缺少硬件 DEP |
| Live ISO，4,608 MiB | 1,180,132 / 1,170,181 | 1,659（166） | WP=1，NX=1；两链各 655,360 个 4 GiB 以上 WB 页 |
| UEFI 重定位，256 MiB | 不适用 / 56,149 | 1,311（73） | 相同对象仅重链接到超出客体 RAM 的首选基址 0x20000000，首启实载 0x0dada000，重启 0x0dad1000 |
| 六项可选功能全关闭，256 MiB | 66,019 / 54,287 | 729（32） | WP=1，NX=1；基础 TTY help，未映射运行时代码 |

默认映像保护的 73 页含头部 1 页、代码 53 页、只读常量 18 页及重定位表 1 页；可写数据 1,238 页，另有 2 页不映射。NX 可用时，代码 RX，常量、头与重定位表 R/NX，数据和栈 RW/NX。无 NX 时所有在位页都不能获得硬件禁止执行保证，写保护仍在。默认 UEFI 四个场景各有 **256 页固件运行时代码保留可写、可执行**，不属于内核 PE；不是全系统 W^X。重定位和正常启动均保留 UEFI ResetSystem。

前七组（非裁剪）均由客体依次执行 `mem`、`sched`、`threads`、`reboot`、`shutdown`，第二次启动重返 TTY，退出码 0，受控盘未变。UEFI 的 COM2 明确记录 ResetSystem cold/shutdown，无返回后回退；BIOS 使用 8042 reset 和 ACPI S5。另用 `media.py` 单独启动 ISO（4,608 MiB）和 USB（256 MiB）各两固件，每次执行两轮调度，回收 4 个线程，前后空闲页一致。USB 不代表通用硬件驱动支持。

**失败保留：** 附加全裁剪首轮脚本仍等待常规根提示符 `TTY1 OS:/> `，实际无文件模块的提示符是 `TTY1 OS:?> `，两链均超时。首轮命令、失败日志和截图保留于 `audit-minimal-first.py`、`validation/audit-minimal.log` 和 `validation/audit/{bios,uefi}-minimal/`。修正外部脚本匹配后以相同二进制重测，结果在 `validation/audit-min-fixed/`。未改系统源码。全裁剪无 Shell 电源工具，不执行该组客体重启关机。

## 复现

解包 `pe-perms-validation.tar.gz` 至独立目录，E 为该目录绝对路径，O 为新建输出目录绝对路径。从匹配源码树的干净检出执行，准备配套 OVMF_CODE / OVMF_VARS、Python 3 及 Pillow 和主仓所需工具。各脚本错误都会非零退出；不要使用 Python `-O`。归档日志已替换本机绝对工作目录。

```sh
bash "$E/build.sh" "$O"
bash "$E/collect-smoke.sh" "$O/smoke" build
bash "$E/host.sh"
python3 -B "$E/media.py" "$O/media"
python3 -B "$E/audit.py" "$O/audit"
bash "$E/minimal.sh" "$O"
python3 -B "$E/audit.py" "$O/audit-min-fixed" bios-minimal uefi-minimal
# 仅复现首轮脚本失败（预期退出 1）：
# python3 -B "$E/audit-minimal-first.py" "$O/first" bios-minimal uefi-minimal
# 对照当前源码树复核归档内的记录：
python3 -B "$E/check-records.py" "$E/validation"
```

已核对 README、路线图、设计、决策与启动手册。更新路线图、设计与启动手册的增量和限制；README 仍标 3A/3B 未完成，D-022 可选防护降级原则不变。未更改版本、工具锁、启动记录尺寸或 CI。未覆盖 KVM、其他固件或真机、切换 CR3 前的临时页表、恶意内核、进程隔离、驱动沙箱、DMA 攻击防护、签名验证及全系统 W^X。
