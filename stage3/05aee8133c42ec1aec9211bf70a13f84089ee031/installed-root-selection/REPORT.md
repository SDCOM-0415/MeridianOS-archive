# 3A-3 / D-029：已安装模板按独立卷标识定位（宿主）

- 2026-12-26 UTC，主仓 `05aee8133c42ec1aec9211bf70a13f84089ee031`。基线 `5875f7d05d40d2285b2ba431e09038eca723aacc`，候选树 `a8d5d9e56025a0a0506294637fef5825bcb5b997`。
- 隔离 Debian 13 x86-64 容器；GCC 14.2.0、Clang/LLD 19.1.7、rustc 1.85.1、sfdisk 2.41.5、mke2fs/e2fsck 1.47.2。临时普通文件，无宿主挂载或物理盘。宿主测试不使用虚拟化加速。本节不含任何来宾通过结论。
- **结论：** 部署模板、宿主选卷和 A、B 两种部署测试光盘封装通过。板级发现、设备控制器和实际来宾选卷不在本节验证范围。当前部署模板仍不挂载根卷，不从磁盘启动程序，不开启登录。无路线图整项勾选。

## 复核方法

在受信任的主仓检出中执行；归档测试及自有工作区均在源码之外。构建工具按主仓固定版本使用已校验的 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。第一次单独构建模板与宿主工具；增加构建配置依赖并更新文档后，在干净目录重建以下全部目标。裁剪实验使用另一独立检出，不复用主构建缓存。

```sh
git diff --cached --check
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-base installed-root-tool all check iso usb
bash "$tests/fixtures.sh" "$work/images"
bash "$tests/select_host.sh" "$work/images"
bash "$tests/selection_media.sh" "$work/images" "$work/media"
# 另一个干净目录，先关闭后开启
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 EXT4_PROBE=0 installed-root-base
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 EXT4_PROBE=1 installed-root-base
```

默认构建通过 surface、boot-map、TTY、console、Shell 和 23 个 Python 用例；其中加速器测试输出的 `(test)` 不算运行 QEMU。普通 PE 476,672 B，Live PE 1,019,392 B（距 1,031,680 B 上限余 12,288 B）。模板 485,376 B，关闭 ext4 后为 455,168 B，不含选择器，显示字符串 `volume provider unavailable`；重新开启后与干净构建逐字节相同。

普通及 Live 的链接 map 均无 `os_installed_select_v1`、`os_installed_discover_v1` 和 `os_disk_installed_inventory_v1`。部署入口对象的 `llvm-nm -u` 显示引用驻留记录读端、设备发现、独立模块表，不引用维护启动或 VFS 路由。部署 `storage.obj` 引用 AHCI 的 probe/read/recheck，不引用 write/flush。检查了改动的 19 处本地文档引用。静态结果不代替设备跟踪。

## 普通文件卷正例

创建前在夹具中独立分配 PARTUUID 和 ext4 UUID，不从磁盘恢复预期值。三份 128 MiB、512 B 扇区文件盘，标准 GPT 128 项，Linux filesystem data，根卷从 LBA 2048、HOME 从 100352 开始，各长 65536 个扇区。两个 32 MiB ext4 文件系统均为单组 4096 B 块、256 B inode、2048 个 inode，特性仅 `filetype,extent,64bit,extra_isize,metadata_csum`，无日志，无系统文件。生成后 `e2fsck -fn` 两次和 `sfdisk --verify` 三次均通过。测试只用 0400 普通文件和 `O_RDONLY`，前后 SHA-256 一致。

宿主链接实际 Rust GPT 解析、ext4 探测、静态模块注册、C 服务适配和 Rust 选择器；用同步文件适配器代替平台设备清单、分区访客及调度上下文。跟踪设备身份采用宿主文件 inode，代次是测试输入，不是假定读取了真实设备代次。仅输入独立计划的卷字段，不模拟部署记录通过。每例新进程；仅 storage、ext4 模块激活，失败的两个位置全部清零。

GCC `-O2 -fsanitize=undefined -fno-sanitize-recover=all`、Clang `-Oz` 各 9/9 通过。首轮各 7 例，第二轮加入两个文件系统预期值不同的正常卷对照，完整重跑。下列为每种编译器相同的关键结果。

```text
A: matched (NOT bound); inventory=2 probes=1 read_calls=32
B: matched (NOT bound); inventory=2 probes=2 read_calls=56
split: matched (NOT bound); inventory=2 probes=2 read_calls=96
reverse: matched (NOT bound); inventory=2 probes=2 read_calls=96
absent: HOME IDs not confirmed; inventory=1 probes=1 read_calls=27
other: root IDs not confirmed; inventory=1 probes=0 read_calls=5
rootfs: root IDs not confirmed; inventory=1 probes=1 read_calls=27
homefs: HOME IDs not confirmed; inventory=1 probes=2 read_calls=51
renew: volume inventory not stable; inventory=2 probes=2 read_calls=96
```

A 使用根卷；B 同盘两分区；split 和 reverse 在两个正常文件盘之间对调枚举顺序，核对设备身份、代次、盘 GUID、分区号、起点、长度及两类 UUID。absent 缺独立 HOME，other 只有 HOME；rootfs、homefs 给出另一合法独立 UUID；renew 仅由夹具在第二次观察时报告不同本地代次。未改动盘面。

## 部署光盘宿主回读

使用同版 `kernel.base` 和 4,112 B 的 `early.img`。独立清单仅为 63 B 测试说明，无系统文件清单的语义。A/B 分别执行 `pack`、`check`、`seal`、接收端 `verify`，以封装凭据和独立计划执行 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-iso`。两次 El Torito 均为 BIOS 引导项 LBA 34（加载 4 扇区）、UEFI 引导项 LBA 280（32768 扇区）。目标回读 BIOS 和 FAT16 两段，UEFI 文件与同一封装 PE 逐字节相同。两张 ISO 各 17,657,856 B。仅记录 SHA-256，不归档镜像。

```text
d6b5ed2149bf2cb5faf62a419f8aed0854e29244408de97c8c282dea52cdcfb4  kernel.base
0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32  early.img
6b196f938d6d64b92ac17035d438a7c040b5b75e9d83731ccbe0c306ac1f3a61  system.manifest
bcb76003737026ff41c64eb3e1d00fdf4ec5e3396b689585ef3d3418aaa465fb  A.kernel.sealed
6627217f081cc64d66023c269092eb3c66385db74c53f5e77489139d99eae20a  B.kernel.sealed
43f44c73e49b9b81ee8b98ffc52b7b77d89eb64a3b2487d45f603d519157ba1d  A.iso
70005fe032ddeeb5bc05231f1b39fe148392a427251ea269b183fd9ae4799178  B.iso
aa48caa4c20a73d45048fdc08164b0c182fcb887dfbb51ced1398487c870f837  A.raw
9326d6e2ed2a06a80c64cd7abba90559ae4edc928056b426fbde88e21ff47672  B.raw
a0877034375215009696a09ce09e287314f631f7a3a791b018520c760a7e1014  H.raw
```

## 拒绝发布根路由的边界

`epoch` 是原驱动本次启动的本地变更计数，不是不可变视图、挂载代次或许可。分区访客只借出 4 KiB 的同步读取窗口；公开资料快照和固定文件试验接口都不能替代生产根。还缺少基于当前设备/卷身份的不可变启动视图、整份部署清单及启动依赖核验、唯一 VFS 根路由原子发布与撤销。即使定位成功也只能报告 `manifest unverified`，随后 `root not bound; stopped`。

## 宿主原始记录摘要

各项均通过，仅保留原始日志 SHA-256 与上述关键段。

```text
d560e2c0c0a52b625cc5f86bc641f7436cffae9081e855517282d85655121662  compile1.log
db52bd3bf54f58f470a27ea8457196ac4b5942482203fd2e9864c4b7cd1e49fb  fixtures.log
9077414a73a8648987a52ebe187a95d57408d8cee197a1afb99c067fb1da3bee  host1.log
79f5018d623f9eceb7f69bf4188aece28aeed655b77a8c0bf2357eb7bb8234fb  host2.log
da21de34d9dffa0cd45ce7b9aa4457f8ae9a1fae68ee6625b56741c30463c965  full.log
67960d8a5b118c37e4d97c5e4592e7b6501f2ad82c9f5b56bcf8c9ebecd41d7a  trim.log
1182832f8a6fe04f0abf92840c3218a220af05d598623d7f26b59dd81e139ec2  static.log
324ba05b9756c0b9b6725b78ab02a333726d37821cddfd3844303b9c5955d275  media.log
```

## 真实 QEMU 尝试：只读 SATA 设备未能接入

2026-12-26 UTC，已宣告独占窗口。在 QEMU q35 TCG 用 A 布局的只读 ISO，并对隔离普通文件盘指定 readonly=on（AHCI 的 ide-hd，未接宿主真实盘、未联网）。QEMU 在 A/SeaBIOS 来宾开始前以退出码 1 退出：



QMP 握手关闭，来宾未执行，无截图和启动串口，B 或 OVMF 未再运行。没有改用可写选项或尝试规避。两份临时文件盘 SHA-256 前后相同。不能把宿主选卷计为来宾通过。完整运行日志 SHA256：5679c1971ea54c0990b5b8884128776ef3d372aa0d1963a150b3202e6017a698；完整 QEMU stderr SHA256：28383007693b7c337e2970be01b8e433c86f1c9f638a077af1b41f13b547592b。
