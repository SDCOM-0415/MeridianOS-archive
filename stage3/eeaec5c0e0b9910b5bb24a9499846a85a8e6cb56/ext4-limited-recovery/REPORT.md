# 仅对可弃人工副本收尾已知 ext4/JBD2 事务

2026-12-26；主仓 `eeaec5c0e0b9910b5bb24a9499846a85a8e6cb56`。开发父提交 `7f63a93831b3cc1d54edeb74495f85198baf70ed`，实测候选树 `a08027639f3c6dea585e3cccffa76a58fe59e686`。如整合到不同父提交，本报告只对应上述候选。

**范围：** 原位尚未写回的已提交副本 32 次、原位已经写回但仍有完整活动提交的副本 32 次，均得到与正常写入自然完成时逐字节相同的 24 MiB 分区。另进程重开 64 次，不再写入或刷盘；五类拒绝共 20 次，均保持整个副本不变。不是一般日志回放、断电试验、系统挂载、账户持久化、登录或 3A 验收。

## 隔离与授权

- 本地 Linux x86-64 容器；Rust 1.85.1、Clang/LLD 19.1.7、GNU Make 4.4.1、Python 3.13.5、e2fsprogs 1.47.2、sfdisk 2.41.5。宿主普通文件测试，无虚拟化加速，无来宾图像；未运行 QEMU。没有真实块设备、已有来宾证据盘或生产卷参与，没有挂载或调用外部修复程序。
- 操作限测试自行生成的全新、可弃普通文件，每份副本使用新建文件和新建 GPT。恢复进程只接受副本文件；独占提供方逐次核对身份、设备号、inode、单链接、设备文件类型排除、固定长度、绑定与分区内范围。重新检查目标写块和屏障顺序。原件不交给该进程。
- **代码里的两次判定**是同一个受控宿主后端执行 `Authorized::allows`：读取前核对预先指定的卷绑定、请求、文件身份、版本、内容、时间和序号；如拟变更，待两次完整提交核验后、第一次写入或刷盘之前再判定。这是软件接口的测试，不是两位审批人，不是用户两次确认，也不代表获得工具、系统或真实设备许可。此测试没有扩大操作范围或请求额外设备权限。清洁匹配只作读取前的判定，不申请变更。
- 每笔取六份正常快照：第 3、4、5、6、7 次刷盘后及最终清洁状态。全部快照置为只读；每次副本操作前后核对**该笔测试期间**原盘与六份快照的 SHA-256，合计 32 个原盘时点、192 份快照。下一笔正常制盘会主动更新同一人工原盘。既未篡改元数据，也未模拟断电、失败写入或损坏样本。

## 构建

从精确索引 `git checkout-index --all` 提取新树，核查八个改动文件摘要、文档链接、围栏和 `git diff --cached --check`。以下命令编译独立目标，省略目标参数另编宿主库。另以 `rustc --edition=2021 -C panic=abort -C opt-level=2 -D warnings --extern meridian_ordered=…` 链接宿主制盘、只读复核和独立副本驱动。

```sh
rustc --edition=2021 --crate-type=rlib --crate-name=meridian_ordered \
  --cfg os_ext4_ordered --cfg os_ext4_recovery -Dwarnings -Cpanic=abort -Copt-level=2 \
  -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1 \
  --target=x86_64-unknown-uefi src/kernel/ext4_probe.rs
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 check
```

使用固定工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，由 Makefile 校验。通过 surface、boot-map、TTY、console、shell 和 23 Python 测试。宿主测试内标有 `(test)` 的启动参数不是实际来宾启动。未生成本批 ISO 或 USB。

对原树与候选用上述 make 前缀分别生成普通 `build/obj/src/kernel/ext4_probe.rs.obj`、部署 `build/installed-root/boot/ext4-system.obj`、`EXT4_JOURNAL_CHECK=1 build/live/ext4_probe.obj`，最后再加 `EXT4_DIR_DIAG=1 EXT4_RSC_CHECK=1 LIVE_RESOURCES=1 VFS_EXT4_DATA=1` 构建合开对象；四组 `cmp` 逐字节相同。

`os_ext4_ordered` 单独编译通过，而引用恢复模块按预期编译拒绝。仅选 `os_ext4_recovery`，或两项同时开并再混用 `os_installed_system`、`os_ext4_journal_check`、`os_ext4_dir_diag`、`os_ext4_rsc_check`、`os_vfs_ext4_data` 之一的六组均出现对应编译拒绝。这些是代码的编译约束，不是运行环境的权限拒绝。

```text
cbd05698467c539ef705aba2d88d27e8b9707061c6c9e3a99b8d7bd6ec90bca3  independent host rlib
bdf6ce60fb1bde4c102e98128d08daa979c5b75f5af6af9eb952860d3747aab2  independent UEFI rlib
747c7aa950da4c4f492c7a3694ba31a8e1be9560ceaf59e9bff3fba3b48b8c50  ordinary
ed1593ec8eb5f442fcc4ab3fe5cea05fd8bb5074c7720928006aa022e66e93e9  deployment
6908b6761004c5ff46f0316d432c9e52c4f3286cfd083c67e8aa6ca67e55e128  journal
a6a476198f41dca16f15fa4c2cc546c9b809040890497d604e106565781e0126  combined
```

## 自然事务与复验

用 `sfdisk --quiet --no-reread --no-tell-kernel` 创建 64 MiB GPT，唯一 Linux 分区从 LBA 2048 开始，占 49152 个 512 字节扇区。分区在新文件中用下列参数生成，另一规模为 `-N 512` 并额外预置五个同级文件。两位置分别是根卷内 `/home/guest/notes.txt`、专用 HOME 卷内 `/guest/notes.txt`，不是实装挂载。目录为 1000:1000、0700，单链接普通文件同属主、0600，目标 inode 表位于块 4 或 5。

```sh
E2FSPROGS_FAKE_TIME=1798050328 mke2fs -q -t ext4 -b 4096 -I 256 -N 256 \
  -O none,filetype,extent,64bit,extra_isize,metadata_csum,has_journal -J size=4 \
  -E lazy_itable_init=0,lazy_journal_init=0,root_owner=0:0 -d - source.ext4
e2fsck -fn source.ext4
debugfs -R 'logdump -a' committed.ext4
sfdisk -J disposable.img
sfdisk --verify disposable.img
e2fsck -fn confirmed.ext4
dumpe2fs -h confirmed.ext4
debugfs -R 'dump /home/guest/notes.txt readback' confirmed.ext4
```

制盘端在每个全新盘上依次写入 12、1、4096、4095、511、512、513、28 字节并实际同步。32 次自然提交均可用 `debugfs` 只读识别，32 个自然终态通过 `e2fsck -fn`，另有 80 次旁文件比对和 160 次只读提交点复核。以上不计入恢复次数与恢复 I/O。

| 一次性副本的初始状态或操作 | 结果 | 调用数 | 每次写块数 | 每次刷盘数 |
| --- | --- | ---: | ---: | ---: |
| 完整活动提交，旧文件 | Applied | 32 | 8 | 4 |
| 完整活动提交，原位已经匹配 | Finalized | 32 | 6 | 4 |
| 上两项完成后再用新进程打开同一副本 | CleanMatch | 64 | 0 | 0 |
| 读取前不允许 | Rejected | 4 | 0 | 0 |
| 复核后撤回许可 | Rejected | 4 | 0 | 0 |
| 已写记录，尚未提交 | Rejected | 4 | 0 | 0 |
| 关闭日志，仍有记录且卷需恢复 | Rejected | 4 | 0 | 0 |
| 已清理记录，卷仍需恢复 | Rejected | 4 | 0 | 0 |

共 84 份一次性 GPT 副本、148 次调用。64 次成功变更之后分区外两段 SHA-256 不变；分区内逐块与同笔自然清洁结果比较，另行 `e2fsck -fn`、文件读回、清洁标志及下一序号检查均通过。64 次重开和 20 次拒绝前后，**整份 64 MiB 副本** SHA-256 均不变。84 份副本的 GPT 检查通过。

```text
RECOVER case=commit layout=A inode=14 seq=1 result=Ok(Applied) decisions=2 reads=159
writes=[1051, 4, 25, 26, 27, 28, 29, 0] fsync_after=[2, 3, 7, 8]
RECOVER case=checkpoint layout=A inode=14 seq=1 result=Ok(Finalized) decisions=2 reads=159
writes=[25, 26, 27, 28, 29, 0] fsync_after=[0, 1, 5, 6]
RECOVER case=repeat layout=A inode=14 seq=1 result=Ok(CleanMatch) decisions=1 reads=121
writes=[] fsync_after=[]
CASE commit Ok(Applied) 32 calls 5088 reads 256 writes 128 sync 1309868797 ns
CASE checkpoint Ok(Finalized) 32 calls 5088 reads 192 writes 128 sync 1718935988 ns
CASE repeat Ok(CleanMatch) 64 calls 7744 reads 0 writes 0 sync 0 ns
CASE deny Err(Rejected(8)) 4 calls 0 reads 0 writes 0 sync 0 ns
CASE revoke Err(Rejected(8)) 4 calls 356 reads 0 writes 0 sync 0 ns
CASE records Err(Rejected(4)) 4 calls 168 reads 0 writes 0 sync 0 ns
CASE closed Err(Rejected(3)) 4 calls 92 reads 0 writes 0 sync 0 ns
CASE retired Err(Rejected(3)) 4 calls 92 reads 0 writes 0 sync 0 ns
RECOVERY 148 calls 18628 reads 448 writes 256 sync 3028804785 ns
PASS 64 clean results + 64 unchanged reopens + 20 refusals; 64 verified e2fsck and 84 GPT on disposable copies
PASS unchanged original hashes: 224 manifest abb82b95aff757560787a654075cd3de08a39b8a00fc50cae23268f103db42e6
```

上表计数均为恢复后端实际 I/O，按 4096 字节块计读写。刷盘使用 `File::sync_all`；`Finalized` 首次刷盘时还没有新写，先确认已在原位的数据。同步计时只是本次观测，不是稳定性能或掉电指标。

## 边界与原件摘要

只测试单笔、固定起点的标准内部日志，有原操作的完整可信预期并符合本库的单块文件规则。没有测试真实崩溃、掉电、设备缓存持久性、扇区撕裂、回写一半、I/O 失败后的重试、日志魔数转义或并发换卷。没有实现通用脏卷扫描、回绕、多事务、撤销、JBD2 校验和、64 位标签、fast commit、空间分配回收、目录创建或跨卷账户提交。已清洁匹配只证明当前状态符合预期，不证明历史；重复执行幂等不代表任意阶段中断均能重启恢复。未修改生产部署、Live 或驱动的写权限；没有实机运行。先导试验以单个 A 卷首笔通过相同主路径与五类拒绝，不计入正式数字。

首笔 A 卷原件时点与自然快照 SHA-256（每项在副本操作前后均相同）；全部 224 项另统计摘要。仅保存文本结论与摘要，不附原件。

```text
e7b71fb7f5ea4b021d0c92a6da11819e2fb35f4082d7bf13a0a6c1db803ca156  A-inode14-seq1-source.img
057a18555f3a363d885fd0e08520fddc2fcf0085ad5e365663971fd1d4db238a  A-inode14-seq1-records.ext4
04000275b8bd44c40806212e06762cbf7ac0690e13b7fedf7666a0292b3a23ea  A-inode14-seq1-committed.ext4
0c0608ace05446df097333e8f9277b731713b7d7ee21a3c7099032fa636850b5  A-inode14-seq1-checkpointed.ext4
3d90f47519410ec9f78d1d9661af6f9a97a8fa4f8e860a649427afeaff39cf9b  A-inode14-seq1-closed.ext4
17d4798e45518b26a10191fb924c9ecd53eef859e22622ee2fd7ebe77d1142d7  A-inode14-seq1-retired.ext4
285f603191924c913922dc05286dfb9eba7bd4cdf63271e22d0023df74afd94e  A-inode14-seq1-after.ext4
```

## 完整日志及摘要清单 SHA-256

```text
1d20b1e7f7323ba400410d0c2a6889b79b00536731eb056c940f3060b0624e5b  recovery-compile.log
8a3048d7309db655b83d6199e314e1cd5461e72b277967654a41cc8615f522e6  recovery-initial.log
82ebb53dc54613ca11ebe749492e712f639d04b72be8353de94ede12d78bc571  recovery-build.log
f53a9e7a75eb0d0949a8e44d86097b2d3833b99284c110b3ff6b31cf6b661d68  recovery-final-test.log
28f80650c99c65209675b974dda1cdd451fe4f05c579aa7ad45be33d8045d6ef  recovery-count.log
abb82b95aff757560787a654075cd3de08a39b8a00fc50cae23268f103db42e6  recovery-inputs.sha256
```

## 主代理独立复验（相同源码树、新鲜人工文件）

用 `git clone --no-hardlinks` 创建独立检出，以精确补丁重放并核对源码树、八个文件摘要、文档链接和暂存区空白检查。重新编译宿主及 UEFI 目标库；在新临时目录重新生成初始文件、快照和一次性副本，不使用开发者的旧磁盘，没有运行 QEMU。两类提交状态各 32 次、64 次清洁重开、20 次预期拒绝全部符合预期，合计 148 次调用、18,628 次块读取、448 次块写入、256 次文件同步；另通过 64 次 `e2fsck -fn`、84 次 GPT 检查，224 项当轮源数据前后摘要不变。第二轮的新人工源摘要与第一轮不同，未把第一轮结果重复计入第二轮。

- 独立完整日志 SHA-256：`bed253349f34e961fe8740c71e7e2b0cc9b8a9f83ff216463fa9ddd256c82e4f`。
- 独立 224 项源摘要清单 SHA-256：`3d744301074228edf8952aa0f87973f51fb526087add7089758a7cc928740531`。
