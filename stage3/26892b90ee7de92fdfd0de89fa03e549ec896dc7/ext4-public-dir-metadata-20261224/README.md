审阅提交 [`26892b9`](https://github.com/KSL-SERVER/MeridianOS/commit/26892b90ee7de92fdfd0de89fa03e549ec896dc7) 与下述本地验证对象源码树严格一致。主仓 main 保持不变，未发版、未触发远程 CI。

# 3A-3：Live 核对公开目录本身

2026-12-24 UTC，x86-64 容器。父提交 `54ec7651d1e2f246b423279ceca6f3a9fcb96b09`（本地父 `e4a1f3642064735752641af08aa5dfd4d197b28a`，相同树 `b21b57e89e74f55e0af8b28576ab6ecf2348bf22`）。本地验证提交 `47e48f3f3cd6d307072692d27280cce9d41a0918`，树 `e605a79ef8cfbd3f7606d68417cff7c95c82ca3b`。以该树限定下列结论。

**通过**：原样 DIR-only Live ISO，SeaBIOS/OVMF × 传统 Virtio/AHCI，4 次冷启动、52 条命令均符合预期。原列表仍返回直接子项；`-d` 只返回指定公开目录本身的元数据。**不证明**目录内容完整或两遍读取之间没有变化，不是挂载、HOME 保留、权限授予、账户登录或完整 ext4 支持。没有更改路线图勾选。

## 构建与容量

工具固定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，使用已有校验缓存并执行 `make tools`。Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、GCC 14.2.0、Python 3.13.5，UTC、LC_ALL=C。父树三组可选配置只构建 `build/live/BOOTX64.EFI`，默认值取同树已有构建实物。候选中双开用最终程序代码（之后仅改文档），再依次切换到 RSC-only 和默认；DIR 单独从干净源码导出构建。命令：

```sh
nice -n19 make -j1 tools
nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 <配置> all check iso usb
```

| 配置 | 父 Live B | 候选 Live B | 距 1,031,680 B 上限 | 本次范围 |
|---|---:|---:|---:|---|
| 默认 | 1,020,416 | 1,020,416 | 11,264 | 仅宿主 |
| DIR：EXT4_DIR_DIAG=1 | 1,022,464 | 1,025,536 | 6,144 | 宿主 + 4 客机 |
| RSC：LIVE_RESOURCES=1 EXT4_RSC_CHECK=1 | 1,026,560 | 1,026,560 | 5,120 | 仅宿主 |
| DIR + RSC | 1,028,096 | 1,030,656 | 1,024 | 仅宿主，不建议叠加 |

四组 all/check/iso/usb 均通过，每组 23 测试。普通 PE（477,696 B）和 BIOS（1,048,576 B）在候选各组逐字相同，相对父各只变 8 B RSDS；默认与 RSC-only Live 相对父仅两处 RSDS 共 16 B 和内嵌 PE 的 4 B cksum 变化。映射表核对新增符号仅在 DIR Live。四种无效配置由 `make -n` 如期拒绝：DIR=2、DIR 且 SHELL_TOOLS=0、DIR 且 EXT4_PROBE=0、双开但 LIVE_RESOURCES=0。三份文档新增链接、标题、代码围栏及既有勾选已核。

首稿双开 1,034,240 B，超限 2,560 B，外层阈值检查未过，未启动。Rust s/z 引入未解析 `copy_from_slice::len_mismatch_fail`；7 个隔离变体中需改既有复制路径才能避开，均弃用。首轮 Clang Os/Oz 对照均余 512 B。复用既有单块区间检查后，同一最终源码只切换 Live 服务对象 O2/Os/Oz，双开分别为 1,033,728（仍超 2,048）/1,030,656/1,030,656 B，未解析符号集合无增减。仅在 DIR Live 为 `module_services.obj` 新加 `-Oz`，Rust 仍 O2。不抬限、不删功能，以上试验链接不作为发布介质。

## 宿主验收

外置 `fixture.py`、`modes.py` 制备 60 个小型合成变体与两套 4,096 权限字；`host.sh src` 使用实际模块注册、GPT、ext4、C 服务与命令解析，仅替换存储和字符设备，额外注入借还错误。GCC C 侧 ASan/UBSan（不查泄漏）与 Clang O2/Os/Oz 各跑一轮，Rust O2 未插桩；每轮 8,346 次显式调用、712,468 断言。双开另用 `rsc.sh src` 在三种 Clang 优化下各通过 222 项、60,847 断言，含原 1,024/8,192 B 路径。

- 单次分区借用，15 次 GPT 读、26 次 4 KiB 读，各位置分别注入 I/O 失败。两遍核对根、目标 inode 及分配；成功样本每遍目标卷块号依次 0、1、4、2、8、3、5、2、0，另查四个同盘其他卷的超级块。未读取目标目录数据块 9、子项 inode 表块 6 和文件正文。该读块边界来自宿主跟踪，并非仅凭客机 I/O 总量推断。
- 根权限通过 256/4,096，目标通过 128/4,096。私有、特殊位、重复 UUID、错代、缺失或重复回调、归还失败、分配或 inode 变化均不发布记录。测试含 123 字节命令、96 个截断前缀、74 个分隔符或 UUID 变体。
- 宿主首轮夹具同名 `report` 编译失败，改夹具名后重测。首个 COFF 比较包含路径相关调试段，改对非调试节和重定位，实物另作完整比较。首个优化范围脚本误计原有 Shell 等 `-Oz`，改与父树已用对象集合逐项对照后通过。

## 客机与实帧

2026-12-24 13:40:23–13:41:23 UTC。外置 `guest.sh --preflight` 后，独占串行 `guest.sh --execute bios/virtio uefi/virtio bios/ahci uefi/ahci`。脚本基于固定 qemu.py 校验参数，QEMU 10.0.13、q35、TCG、1 核、256 MiB、无网络。只读 ISO、私有 OVMF 变量；每台只给一块 128 MiB 合成稀疏 GPT 的独立只读源副本，snapshot=on，客机见可写覆盖。五个 2 MiB 资料分区均为合成受限 ext4 元数据，不是真实挂载卷，也不作 fsck 结论。

每台逐字比对 TTY 提示符之间 13 条命令。以下用 i=1..5 表示两个 GUID 的最后一位；除特记外取同一 i。原始命令示例：

```text
disk ext4-dir -d 5a37b0d8-2000-4000-8000-000000000001 39784aa1-1000-4000-8000-000000000001 /home
ext4-dir: dir inode=17 generation=287454020 uid=0 gid=0 mode=0755
```

1. `version` 返回 dev (TTY ABI v1)，首尾两次 `df` 均为易失 RAMFS 0/32。未挂载 DATA；内核日志 `MODULE unavailable id=6 status=-7` 为可选 FAT32 初始化未成功，不是 ext4 成功的依据。
2. i=1 的 `-d /home/data` 显示用法、无盘读；分区 1 配 FS UUID 2 返回 -16；i=5 链接类型标志返回 -14。
3. i=4 目标目录数据块校验和损坏，旧列表 -16，而 `-d` 仍能核验目录 inode。i=2 为 0700，两个模式均只报 -15。
4. i=3 返回 `generation=0 uid=65537 gid=4294967280 mode=0555`。i=1 不带 `-d` 仍是 `ext4-dir: entries=1`、`file leaf` 两行；带 `-d` 返回上述记录，无子项。

每台暂停、入 Shell、每条命令后、完成、实帧后共 17 次 QMP 取样；ISO 与资料盘写次数、写字节、flush 次数均为 0。资料盘全程读 278 次 1,504,768 B，其中命令段 276 次 1,503,744 B；ISO 在命令段无读取。ISO、母盘与独立副本分别核对前后 SHA-256。取帧后由宿主终止客机，不是关机测试。4 张 PNG 均本地逐张查看，仅记摘要；同固件两种设备末屏一致，启动串口分别见 `VIRTIO-BLK: vd0 protected 128 MiB`、`AHCI: sd0 protected 128 MiB`。

[构建与输入](inputs.tsv) · [完整日志摘要与结论](logs.tsv) · [客机与帧摘要](guests.tsv)。未测试默认/RSC/双开客机、USB 启动、安装、写入、真实设备或真实账户。
