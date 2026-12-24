# 3A-3：双卷标识的 ext4 普通资料只读快照

公开源码：[Meridian OS `93b70fe`](https://github.com/KSL-SERVER/MeridianOS/commit/93b70fe89804e27bf6f189646c2413ac5c08acd4)，与下述本地候选的 Git 树完全一致。全量日志只保留摘要与结论，见 [校验记录](checks.tsv)。

2026-12-24 UTC，Debian 13 x86-64 云容器。候选 `a7b15504707440b0fda9a929e1a6340c31652a18`，树 `a1fb48d73e6c22e828911f4a37ae5a60f9d20c6c`，本地父 `aebc6eb4a1c0be6623d9b07506534f88c7cd2ac9` 与主仓 `5e52d000b0eec450a53bf2cd30bb3fce9cc8931d` 同树。未验收整个 S3-VFS、S3-CACHE 或 3A。

## 范围

默认关闭的 `VFS_EXT4_DATA=1` 增加 VFS v1 表尾 `open_ext4_data`。仅可信控制台服务显式指定 GPT PARTUUID、预期 FS UUID 和绝对路径。原 ext4 公开资料检查不变，VFS 不发布有执行位的文件；这是读取后的附加筛选，不表示底层从未读取过这些块。静态专用 8192 字节缓冲区，每份快照占原八个位置句柄之一；同类全局只能打开一份。成功后每次读取至多 1024 字节，保留打开时的元数据与内容。重新打开总是重新读取。没有跨打开缓存、挂载、根选择、执行、权限授予、持久写入或用户接口。属于受限无日志格式；不能保证并发改盘时原子一致，UUID 也不认证来源。

## 宿主

仓外合成 5 个 GPT 普通资料分区及 48 份小型 ext4 变体。使用实际 Rust 模块注册表、VFS、GPT、ext4 和 C 服务表，文件模拟只读存储借块及末尾复核，服务上下文由测试端控制，另注入可选表失效和错误报告。宿主 `SHELL_RAMFS=0`，产品保留默认 RAMFS。测试专用观察者只在下一次有效借用时检查缓冲区全零，不保留地址。

- `rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=2`，VFS 启用 `--cfg os_vfs_ext4_data`；另检查有无 RAMFS 分页、目录和顺序描述符的对象编译。C 端用 GCC `-O1 -fsanitize=address,undefined -fno-sanitize-recover=all --param asan-globals=0`（关闭泄漏检测）及 Clang `-Oz` 分别运行。未给 Rust 对象加消毒器。
- 两套各通过 289,788 项断言。8 KiB 非相邻逆序双 extent，24,579 个窗口覆盖起点 0–8192、跨块和 EOF；长度 0、1、1023、1024、1025、4095、4096、4097、4098、8191、8192、8193，另测两块连续对照。零长度和超上限明确拒绝，不返回截断内容。
- 33 组损坏、权限、类型或路径拒绝，含孔洞、次序错误、重复物理块、未初始化、覆盖目录、越界和位图不符。4,096 种模式中 32 种公开无执行位资料成功，224 种执行位组合不发布，3,840 种非公开或特殊位由原提供者拒绝。
- 15 个 GPT 和 19 个块借用位置逐一注入 I/O 错误，另测 FS UUID 不匹配或重复、末尾卷头和清单变化、16 项提供者故障、借还失败与重入。失败输出清零、不发行令牌。4,214 次新借用初始全零。
- 错误所有者、普通槽满、第二份资料请求、关闭和停服、陈旧代次、旧 1 KiB 接口均按约定处理。同一双标识下更换宿主合成字节，旧句柄仍读原值；关闭重开看到新值。未在客机修改介质。
- 刷新、时间、资料开关 8 种组合：原末字段偏移均为 288，后续槽依次 296、304、312，缺失时保留空指针。6 个非法配置按预期在 Make 解析时拒绝。文档本地文件目标及围栏已核对。

## 构建

本地复用已逐个校验的固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。Clang/LLD 19.1.7，Rust 1.85.1，NASM 2.16.03。独立干净检出，先 `make -j1 tools`；再 `nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`，默认与附加 `VFS_EXT4_DATA=1` 均通过。独立测试版用后者配置和外置 Live 调用者运行 `all check iso`，不生成其 USB。各组通过 5 个宿主二进制和 23 项脚本测试。

| 配置 | 普通 PE（B） | Live（B） | 余量（B） | ISO（B） |
|---|---:|---:|---:|---:|
| 默认 | 477184 | 1019904 | 11776 | 20260864 |
| 仅启用资料快照 | 479232 | 1023488 | 8192 | 20269056 |
| 同配置外置调用者 | 479232 | 1025536 | 6144 | 20273152 |

默认与父版比，普通 PE、Legacy 各仅 8 个 RSDS 标识字节不同，Live 差两处各 8 字节的标识及内嵌 PE 校验值 4 字节；不是字节同一。各配置复核内嵌 PE、长度与校验、ISO 三份 Live；两套产品 USB 的 BIOS 与 FAT 路径均含预期 Live，未做 USB 启动。外置版仅替换 Live main 调用者，78 个共用常规对象除 COFF 时间戳外一致，普通 PE 和 Legacy 镜像逐字节一致。

## Live 客机

2026-12-24 15:19:51–15:20:18 UTC。QEMU 10.0.13，独占串行 4/4 通过，无重跑。启动前两遍静态预检均无客机，第二遍已加强外置串口整行匹配。下列为实际参数的路径无关形式；命令、输入、日志和实帧摘要见 `checks.tsv`。仓外调用者和测试程序不进产品。

```text
qemu-system-x86_64 -L <firmware> -machine q35,accel=tcg -m 256M -smp 1 <firmware-args>
  -drive if=none,id=meridianboot,format=raw,readonly=on,file=<ISO>
  -device ide-cd,bus=ide.0,drive=meridianboot,bootindex=1
  -drive if=none,id=meridiantest,format=raw,snapshot=on,file=<copy>
  -device <data-device> -boot strict=on -nic none -monitor none -display none -S
  -qmp stdio -chardev file,id=tty,path=<tty>,input-path=<fifo> -serial chardev:tty -serial file:<kernel>
BIOS: SeaBIOS; virtio-blk-pci,drive=meridiantest,disable-modern=on,disable-legacy=off,queue-size=128,vectors=0
UEFI: -drive if=pflash,format=raw,unit=0,readonly=on,file=<OVMF_CODE_4M.fd>
      -drive if=pflash,format=raw,unit=1,file=<private-vars>; ide-hd,bus=ide.1,drive=meridiantest
```

每台只附只读 ISO 和 128 MiB 合成 GPT 资料盘的独立 0444 副本，5 个分区各 512 个 4 KiB 块。资料设备对客机可写但指向一次性快照，未连接真实盘。QMP 核对无 KVM，两盘从暂停、启动、各命令结束至截图后累计写次数、写字节和 flush 均为零；不把私有固件 VARS 计为资料盘。ISO、资料盘原件和副本前后 SHA-256 不变。测试端正常发 SIGTERM 结束，清理临时介质，重取独占锁时 QEMU 为零，已释放锁。

| 版本 | 固件 / 总线 | 资料读次数 | 资料读 B | 光盘读 B | 结果 |
|---|---|---:|---:|---:|---|
| 原样启用 | SeaBIOS / Virtio | 2 | 1024 | 1050624 | 启动与 TTY 通过 |
| 原样启用 | OVMF / AHCI | 2 | 1024 | 1181696 | 启动与 TTY 通过 |
| 外置调用 | SeaBIOS / Virtio | 305 | 1670656 | 1052672 | 启动、8 例与 TTY 通过 |
| 外置调用 | OVMF / AHCI | 305 | 1670656 | 1181696 | 启动、8 例与 TTY 通过 |

两台外置版各多读 1669632 B（含元数据和拒绝路径）。首次控制台服务轮询借用实际 VFS 表，对 `/docs/note` 依次测试物理块 13→10 的两段公开文件、非公开祖先、第二段有洞、8193 字节、另一内容、FS UUID 错配、PARTUUID 不存在、再读首份。实测返回 `0/-15/-16/-14/0/-16/-4/0`，失败输出清零；内核串口记录错误码绝对值。成功各核对 8192 字节、跨块和尾端、元数据、独占满槽、错误所有者、原 1 KiB 入口拒绝、关闭后陈旧句柄。内核串口各有且仅有一次：

```text
VFD PASS 8 cases 3x8192 cross-boundary ownership stale legacy-limit released
```

四台均在 TTY1 依次执行 `version`、`df`、`tty`、`echo data-ok`，共 16 条响应匹配，资料盘零新增读取。原样版没有测试输出，外置版仅内核串口有标记。QMP 各取一张实际 PNG；同固件两版字节一致，已目视核对两种画面，均显示 RAMFS 0/32、TTY1 canonical、data-ok 后返回提示符。公开文本仅列截图摘要，不附原始帧或镜像。没有测试 BIOS/AHCI、UEFI/Virtio 交叉组合、关闭开关版启动、普通安装链 smoke、真机或跨打开缓存。
