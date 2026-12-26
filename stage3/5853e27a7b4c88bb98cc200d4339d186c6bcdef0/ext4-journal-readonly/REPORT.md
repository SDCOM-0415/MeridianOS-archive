# Live ext4 内部日志只读检查：宿主构建与独立复核

- 日期：2026-12-26；主仓：`5853e27a7b4c88bb98cc200d4339d186c6bcdef0`；开发基线：`6ff04818aaa819b570d00d681b3f9a0b54c74ba2`；独立检出测试树：`50e9d2508cda9fffdc8e4209c7290a441d37369b`。集成如有其他改动，以下结果只对应这棵树。
- 环境：Linux x86-64 隔离容器，Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2.0、GNU Make 4.4.1、e2fsprogs 1.47.2、sfdisk 2.41.5；本报告仅记宿主，未用虚拟化加速。真实来宾结果及 PNG 另见主报告。
- 结论：独立诊断可在标准普通文件盘上双次检查指定的空闲内部 JBD2 格式。没有授予任何写权限，没有验证挂载、全盘块归属、日志回放、断电恢复、账户保存或登录。未变更路线图勾选。

## 构建

使用固定工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，由 Makefile 再校验。以下每组从独立干净树运行，通用前缀为 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328`。

- 原基线及候选分别执行 `all check build/live/bios-kernel.inc installed-root-base`；另在候选执行 `EXT4_JOURNAL_CHECK=1 all check iso installed-root-base`。三次各通过 surface、boot-map、TTY、console、shell 宿主测试与 23 个 Python 测试。
- 对照：原版和候选默认 Live 均为 1,018,368 B。普通与部署 ext4 目标文件各自逐字节相同；默认 Live 和部署 PE 的 `.text`、`.data`、`.reloc` 分别一致，`.rdata` 分别差 20、8 B（含 CodeView 记录），**完整 PE 摘要不同**。部署内核在候选默认与日志检查选项间摘要相同。
- 日志检查版 Live **1,025,024 B**，距 1,031,680 B 上限余 6,656 B。主固件与介质摘要见下。USB 初次因构建卷余量不足未执行。
- 独立交叉编译所涉对象（非整盘组合验收）：仅 `EXT4_DIR_DIAG=1`、`EXT4_RSC_CHECK=1 LIVE_RESOURCES=1`、`EXT4_JOURNAL_CHECK=1 EXT4_DIR_DIAG=1 EXT4_RSC_CHECK=1 LIVE_RESOURCES=1 VFS_EXT4_DATA=1 FAT32_DIR_DIAG=1`。新选项值 2 和依赖 `EXT4_PROBE=0` 时配置拒绝均符合预期。新增文档本地链接、围栏与 `git diff --cached --check` 通过。

```text
1fe22a172f0962044f322ea4d3e371fa3ebc41e2c1aab0bee906cc36d17331e2  upstream default Live
5212591c237e7a12f1150e9f14907d35949978949083e52592536f385de745ee  candidate default Live
02faccde7b7bceabad7b245837cc2602180d7e45c6828a253168afd671bf805e  candidate kernel.base
cfbeac3f4b19d3e9f1d0140d03d2d9aa55645b8059a1389f48d1962cc9d8eff3  candidate journal Live
1ac757d61adef48f0929292d65b0e4659831df1ca60c0862bc4d9ab665d98772  candidate journal ISO
```

## 只读宿主实测

仅使用隔离的新建普通文件，无块设备、无系统挂载。例：24 MiB 新文件，执行 `mke2fs -q -t ext4 -b 4096 -I 256 -N 256 -O none,filetype,extent,64bit,extra_isize,metadata_csum,has_journal -E lazy_itable_init=0,lazy_journal_init=0,root_owner=0:0 -U 912bbd12-7fbb-4dd2-837b-186c333ee8a1 -J size=4 part1`。第二卷 64 MiB、1,024 inode、8 MiB 日志、预置普通目录和文件；无日志对照卷 8 MiB。用 `e2fsck -fn`、`dumpe2fs -h` 与 `debugfs -R 'stat <8>'` 只读交叉核对；`sfdisk --no-reread --no-tell-kernel --quiet` 生成 GPT，`sfdisk --verify` 核对。

宿主夹具用 O_RDONLY 读取同一普通文件，按只读接口复用单一借用缓冲，提供传输、设备戳和输出采集；实际执行生产 Rust GPT 扫描、模块注册、ext4 解析和 C 表尾、Shell 命令处理函数。不是实际硬件、真实 TTY 或设备枚举。Rust `--edition=2021 --crate-type=lib --emit=obj -C panic=abort -C opt-level=2 --cfg os_ext4_journal_check`，C 分别 `gcc -O2 -fsanitize=undefined -fno-sanitize-recover=all` 与 `clang -Oz`，编入 `OS_EXT4_JOURNAL_CHECK=1` 的 Live 诊断。

- 单日志卷、双日志卷、双日志卷加无日志卷三组；两种编译器合计 10 次日志目标运行，每次 2 次模块调用及 1 次命令调用，共 30 次实际访问；另有 4 次常规无日志访问。三组整盘前后 SHA-256 均一致。无畸形卷、未构造拒绝样本。
- 宿主夹具初版编译失败：`os_module_release_v1` 参数类型错误（要求 u64 token）。仅修正夹具并重建，两种编译器均通过。
- **来宾首盘失败**：首个宿主正例的外层 26 MiB 仅 53,248 扇区；虽然宿主读文件成功，但传统 Virtio 只读盘的 `setup_virtio` 先调用 `data_capacity`，低于 `OS_INSTALL_SECTORS=131072`，因此不建立可读传输。Legacy 命令返回 `GPT: incomplete inventory or I/O failure.`，不是日志检查通过。保持原盘不动，另用 sfdisk 建 64 MiB 外层 GPT，同一 24 MiB 分区完整照搬并逐字节核对，起点仍为 LBA 2048。新盘 `e2fsck -fn`（核实分区）、`sfdisk --verify`（整盘）、两编译器宿主实读全部通过。未更改设备准入、固件、写保护或检查逻辑。

```text
Filesystem features: has_journal filetype extent 64bit extra_isize metadata_csum
Journal features: (none)
Journal start: 0
PASS JBD2 volume=16384 journal=2048 peers=2 visits=3 gpt=9 stamps=6 page_loans=66 peer_loans=12
PASS plain volume=2048 journal=0 peers=2 visits=2 gpt=6 stamps=0 page_loans=18 peer_loans=4
CLI disk ext4-journal 91da34cd-9a1e-49ac-8bf1-9a0767f61bd1 912bbd12-7fbb-4dd2-837b-186c333ee8a1
ext4-journal: read-only JBD2 blocks=1024 sequence=1; no replay
db58ef2b98209fd025df54c40e0971dd7dd95d68512c475fc8bfe7b9d5651f2b  original 26 MiB GPT (host only, guest failed)
3f33c1823a6182528f909008919795e4a16e7db925c15784043801052db19633  identical 24 MiB ext4 partition
0cf4067665ab93a37181d2554384fa91c9c2253776b3c1124737ba1cdabe832a  fresh 64 MiB GPT
```

## 原始日志 SHA-256

早期仅模块的原型在旧基线上通过普通样本与 `all check iso usb installed-root-base`，不代替上面带命令的正式候选。以下保留其摘要以区分范围。

```text
30be66eb2522018df0bef55ca3f9b122bd6ab756b556b2d71269d51ffa5cc866  mkfs.log
f3f764b37a2f62ee8cbf692065f8f9f88dffaf4c514554c31bbe5867a0313c58  objects.log
d1efd5ba0930371ec292d9c4c99f6bbc70e76c02818835df1ef15c16da08ac4a  host-build.log
071c20db655403e2d41b935ae21e6a33342ee1d5207ae21e3acd63d3648d3c1a  host-build2.log
f3aa610b76660dcd9bdc1919ef17aee3d6b0fd8ce1a3439f614407cdec674dfa  host-run.log
da6f0fc241147783f0f0be45ee025598db59b505ba1755cdad46ad6c8bd5de07  media-j1.log
66ef8ce656c37b10aeae5a6a55da2d344a917c734f62732cc42d311f5cd4553e  check-bytes.log
a33192694b00b265bd7c287f3e99f5a1d5bfed493493baef301b96fc386e1df2  media-journal.log
bb32cd85e8a8dd7c7292761b3ebf1e674884e23a52f3bf4d72a78cdb5acb98f3  compare.log
26fc42554dec077b35449db1e22a5ee49a7b38fc07aa37006983711bf52ae0cc  flags.log
3ac926a0d4b8a3d58ca98cc0651dc6ba7fa338f8ad2439e40c9d8414c2f14c13  validate.log
071c20db655403e2d41b935ae21e6a33342ee1d5207ae21e3acd63d3648d3c1a  host-build3.log
1134e89b6934252e7d380e569e96d8a75c84bb4a133a7132fec6ead15b980159  host-run2.log
926fb6d4da9585839ad1d9f39d0cff30df9f72504f26652b7e01f7e24dc4871c  guest.log
70c18dea1566bb36b645fd86ab3fb6b23438257e35968787661f2719c1ebf535  guest64.log
```
# 日志检查候选重放复验

- 日期：2026-12-26；主仓 `5853e27a7b4c88bb98cc200d4339d186c6bcdef0`，正式 parent `81719fba37b37c90945fa18de914a421ae02a5cd` / tree `0d739ed62022ae3d2523de1ac0a5f4a799c4b46d`，重放后受测 tree `433b72ba2dea1d3000626328ac26283492927b49`。原补丁直接 `git apply --check --index`、`git apply --index`，没有冲突、没有手工改动；`git diff --cached --check` 通过。
- 原候选树 `50e9d2508cda9fffdc8e4209c7290a441d37369b` 的 Live 主体没有因部署专属的 parent 变更而变化。以同一固定工具缓存（由 Makefile 校验）从新树独立检出，用 Rust 1.85.1、Clang/LLD 19.1.7，在隔离 x86-64 Linux 宿主执行如下构建及文件比较。旧文件是此前双固件实测使用的 ISO 和 Live PE，并非同一目录下的别名。

```sh
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 EXT4_JOURNAL_CHECK=1 all check iso
cmp "$prior/build/live/BOOTX64.EFI" build/live/BOOTX64.EFI
cmp "$prior/build/MeridianOS-x86_64.iso" build/MeridianOS-x86_64.iso
```

五项宿主程序测试与 23 个 Python 测试通过；Live PE 1,025,024 B；两个文件都逐字节相同，故只引用同一介质的实际来宾结果，未重复启动。未把部署专属启动路径、USB、账户写入或日志重放算作此轮验证。

```text
PASS identical build/live/BOOTX64.EFI
cfbeac3f4b19d3e9f1d0140d03d2d9aa55645b8059a1389f48d1962cc9d8eff3  BOOTX64.EFI
PASS identical build/MeridianOS-x86_64.iso
1ac757d61adef48f0929292d65b0e4659831df1ca60c0862bc4d9ab665d98772  MeridianOS-x86_64.iso
3681c3dd8199afb0697d0c721e4f233589e7933db03c8d788fe86634657edf6c  replay.log (full, SHA-256 only)
```

## 双固件日志预检与首次失败

在隔离 QEMU q35 单核 TCG 逐一使用 SeaBIOS、OVMF。光盘和唯一人工 GPT/ext4 数据盘均使用只读后端，传统 Virtio 设备，无网络。光盘镜像 SHA-256 1ac757d61adef48f0929292d65b0e4659831df1ca60c0862bc4d9ab665d98772。测试前后合规人工盘 SHA-256 0cf4067665ab93a37181d2554384fa91c9c2253776b3c1124737ba1cdabe832a 均相同。

首轮仅 SeaBIOS：26 MiB 外层人工盘小于已实现的只读 Virtio 容量下限 64 MiB，返回 GPT: incomplete inventory or I/O failure.；没有到日志解析。批次失败并停止，未运行该次的 OVMF。根因核对后重建 64 MiB 外层 GPT（同一 24 MiB 正常 ext4 容器，逐字节一致，未更改软件守卫或 ISO），重新公告双固件独占复验。

| 固件 | 数据盘命令前/后读字节 | 写字节/写操作/刷盘 |
| --- | --- | --- |
| bios | 0 / 176,640 | 0 / 0 / 0 |
| uefi | 0 / 176,640 | 0 / 0 / 0 |

两组均正常冷启并通过维护终端切换与关机，执行显式只读命令并得到同一结果。有日志的样本只被查询，未挂载、回放、写入或断电恢复。

```text
disk ext4-journal 91da34cd-9a1e-49ac-8bf1-9a0767f61bd1 912bbd12-7fbb-4dd2-837b-186c333ee8a1
ext4-journal: read-only JBD2 blocks=1024 sequence=1; no replay
```

| 证据（全量仅留摘要） | SHA-256 |
| --- | --- |
| 最终 bios serial.log | `1ce96a4f6068e335f49088f691b6f7408528bc84ee531ff86d437eafb5d58e69` |
| 最终 bios kernel.log | `7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81` |
| 最终 bios qmp.log | `1266e3ee7b62f427060ca15c5455854bdc438fdb9ce5faa249b414674ca2587a` |
| 最终 bios screen.png | `3e97a35b921deabad3b1e0257cf3a94adf488f295c554d4288ae590fe25aec56` |
| 最终 bios results.json | `790dbf897bde3b34935c1ee073be797459e7b4429fc436df629012319588a40c` |
| 最终 uefi serial.log | `c911ad2250fc0aed29e5fa14586fed587b5110ce07fb0eafda536464d8e98e6b` |
| 最终 uefi kernel.log | `f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb` |
| 最终 uefi qmp.log | `d2d41779cc14ed9661ba64ef22dbaa656aabe89f8ec1fe4139e0364349a8ed15` |
| 最终 uefi screen.png | `c7f1f8db3b996a79919c1b8a069b7a818b6885fb2ad4e923d765f14c02c1328b` |
| 最终 uefi results.json | `8cd4693cd82a3e4a07c3fda5ea96d1d9c5364bf5571b4c3fd75debbe53a66911` |
| 首轮 BIOS serial.log | `04bd16961831ee594aa173e9d1307470fe8a55c4c60812b40217116efd045aa2` |
| 首轮 BIOS kernel.log | `67a70adfb786cfbf359307eb26a21f277d146a4dacb403fd0507eb1bfd3555b9` |
| 首轮 BIOS qmp.log | `d9d043fa15175c74d60b111703e885cc9387f475091be9f92217e528135a61d8` |
| 首轮 BIOS stderr.log | `f9a0bd6d5e1d808b008398c3908f7520738cd303199c37449c2a026b41129015` |
| ext4-journal-run.log | `ed4a455eb2db4b87b0f266e014a673072b626ae95b93f18f7fc5ede4f339d5a0` |
| ext4-journal-64-run.log | `d06379479d456cb3325b417807363640f7a5ac7ad5d145cf6848a18418c40c2f` |
| ext4-journal-64-preflight.log | `3f49cade8ea25cb054ae32fa0dad5dea587e806167e7a8bb7c1892612a14b095` |
| ext4-journal-guest.py | `e03b3e47c773751bfa9918ac15a64c80219f1ac3e67b742b4d87f0ab6a63e8d8` |
| ext4-journal-64-guest.py | `4276db612dddb428289460c00230e570e53ab57a9f2733e7b85d5020f0c92901` |

首轮盘 SHA-256 db58ef2b98209fd025df54c40e0971dd7dd95d68512c475fc8bfe7b9d5651f2b；失败批未到成功观察点，未生成验收截图。两张最终正常画面可私下附送。
