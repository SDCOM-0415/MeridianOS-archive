# 离线 JBD2 单一已知提交点：只读复核

2026-12-26，主仓 `7f63a93831b3cc1d54edeb74495f85198baf70ed`。以下开发测试的父提交为 `a440078ce73cf67f094db3dcafcee2dd7e93ca66`，独立检出候选树 `2d0337c0e208e36b2ea51b8e0c91dacd801657fa`。后续集成如有其他变更，以此树为本报告范围。

**结论：** 32 份日志已提交、原位尚为旧文件的副本，32 份日志已提交、原位已换成新文件的副本，均识别正确；96 次不满足条件的请求均未给出成功结论。受检端仅提供整块读取，160 次调用合计读 7,680 个 4 KiB 块，128 份快照全量 SHA-256 前后一致。**没有执行任何回放、修复或断电试验。** 无真实设备、系统挂载、启动或账户操作。

## 环境与方法

Linux x86-64 隔离容器，Rust 1.85.1、Clang/LLD 19.1.7、GNU Make 4.4.1、Python 3.13.5、e2fsprogs 1.47.2、sfdisk 2.41.5。宿主测试，无虚拟化加速；独立库不进启动链，本批未运行 QEMU，无来宾截图。

1. 用 `git checkout-index --all` 提取完整候选，核对六个改动文件摘要、文档相对链接、围栏和 `git diff --cached --check`。用以下命令编译独立库，并去掉目标参数再构建宿主库。独立制盘程序与只读核验程序分别以 `rustc --edition=2021 -C panic=abort -C opt-level=2 -D warnings --extern meridian_ordered=…` 链接。
2. 只在隔离目录生成全新的普通文件。各盘 64 MiB，`sfdisk --quiet --no-reread --no-tell-kernel` 建唯一 GPT 分区，起点 LBA 2048，长度 49152 扇区。用 `mke2fs -q -t ext4 -b 4096 -I 256 -N 256 -O none,filetype,extent,64bit,extra_isize,metadata_csum,has_journal -J size=4 -E lazy_itable_init=0,lazy_journal_init=0,root_owner=0:0 -d -` 制作 24 MiB 分区内容，初始 `e2fsck -fn`。位置 A 卷内路径为 `/home/guest/notes.txt`，B 为 `/guest/notes.txt`，每个位置再用 `-N 512` 加五个同级文件，覆盖 inode 表块 4 与 5。不是两卷挂载。
3. 使用库内既有替换功能在每份新人工盘上依次正常保存 12、1、4096、4095、511、512、513 和 28 字节。**制盘端实际写入并刷盘**；第 3、4、5 次同步后和最后清洁时各取一份自然状态副本，未构造损坏或改写元数据。用 `sfdisk -J`、`sfdisk --verify`、`debugfs -R 'logdump -a'`、`dumpe2fs -h`、`e2fsck -fn` 及 `debugfs -R 'dump 路径 readback'` 交叉核对。32 次提交日志和 32 次最终文件检查、8 次 GPT 检查、80 次同级文件检查通过。
4. **核验端不写。** 只读程序另行打开刚生成的权限 0400 分区副本，按 `Source::read` 复核文件身份、单链接、容量、绑定、块范围；不提供写入、刷盘或恢复回调。每次事务调用五次。原操作、时间、版本及预期序号由测试外部给定，不从描述块推导。每次成功均实际走两遍路径、分配归属、日志头、描述块、两个完整副本、提交块和空白终止块核对。制盘及外部观测 I/O 不纳入下表。

| 观测时点或请求 | 结果 | 次数 | 读取块数 |
| --- | --- | ---: | ---: |
| 记录已刷，尚无提交 | Incomplete | 32 | 1312 |
| 提交后，原位仍为旧内容 | Original | 32 | 2816 |
| 同一提交，调用者期望下一序号 | Unexpected | 32 | 704 |
| 原位写回后，尚未关日志 | Replaced | 32 | 2816 |
| 已清洁，不再是活动日志 | OutsideProfile | 32 | 32 |

```text
records.ext4      seq=1 expected=1 Err(Incomplete) reads=41
committed.ext4    seq=1 expected=1 Ok(Original, version=1, bytes=12) reads=88
committed.ext4    seq=1 expected=2 Err(Unexpected) reads=20
checkpointed.ext4 seq=1 expected=1 Ok(Replaced, version=1, bytes=12) reads=88
after.ext4        seq=1 expected=1 Err(OutsideProfile) reads=1
AUDIT-ONLY 160 calls 7680 block reads, no write interface
PASS 128 digests unchanged; 32 e2fsck, 32 logdump, 8 GPT, 80 peer files
```

## 构建与差异

```sh
rustc --edition=2021 --crate-type=rlib --crate-name=meridian_ordered \
  --cfg os_ext4_ordered -Dwarnings -Cpanic=abort -Copt-level=2 \
  -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1 \
  --target=x86_64-unknown-uefi src/kernel/ext4_probe.rs
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  all check build/live/bios-kernel.inc installed-root-base
```

固定工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 由 Makefile 复核。另用同一命令前缀构建 `EXT4_JOURNAL_CHECK=1 build/live/ext4_probe.obj`，及在此前提下加 `EXT4_DIR_DIAG=1 EXT4_RSC_CHECK=1 LIVE_RESOURCES=1 VFS_EXT4_DATA=1` 的对象。基线使用其原始源码与对应 rustc 目标参数。

候选独立库宿主和 UEFI 目标编译通过，默认 surface、boot-map、TTY、console、shell 以及 23 Python 测试通过；Live PE 1,018,368 B，余量 13,312 B。普通、部署、只读日志、四选项合开四组 ext4 对象均与父提交单独编译的对象 `cmp` 逐字节相同。

```text
340736c45294fcf570cd074b3066a49a585606edba4e130be4c6f4a9f52fc20d  ordered host rlib
a3a83f5959c930e6e941c62bc723bbfaeee2bf167b742325f52a0662e36622f1  ordered UEFI rlib
5212591c237e7a12f1150e9f14907d35949978949083e52592536f385de745ee  default Live
43f1335a42147d55b83d0446b645e0ec25d683b096a8d0bf29e284f46881ba91  kernel.base
747c7aa950da4c4f492c7a3694ba31a8e1be9560ceaf59e9bff3fba3b48b8c50  ordinary
ed1593ec8eb5f442fcc4ab3fe5cea05fd8bb5074c7720928006aa022e66e93e9  deployment
6908b6761004c5ff46f0316d432c9e52c4f3286cfd083c67e8aa6ca67e55e128  journal
a6a476198f41dca16f15fa4c2cc546c9b809040890497d604e106565781e0126  combined
```

**初版对照未通过。** 首轮及第二轮共享辅助函数改写后，普通和部署对象一致，但日志和合开对象与基线有字节差异。首轮 `cmp -l` 用管道截断差异时同时出现 `EOF` 和 `write failed`，不算一致。保留原清洁入口的类型并内联布局和备份判定后，日志对象单独复查一致；上面四组通过值来自最终精确树。早期单独位置 A 的八次试验不计入最终数字。

**边界：** 只识别已知的单一活动事务，并非一般扫描。已回写时只验证当前状态与日志一致，不能证明历史旧内容。没有篡改元数据、故障注入、物理断电、真实安装或登录。未验证魔数转义样本、回绕、混合回写、撤销、外置日志、JBD2 校验和或 64 位标签。未验证完整介质或真机启动。该观察不是恢复授权，不改变路线图勾选。

## 原始日志 SHA-256

```text
1d20b1e7f7323ba400410d0c2a6889b79b00536731eb056c940f3060b0624e5b  audit-compile.log
1d20b1e7f7323ba400410d0c2a6889b79b00536731eb056c940f3060b0624e5b  audit-compile2.log
67d8888ca5eeed5e1749397deaac65877a7c0a220359e1bab0b13307ea3d6693  audit-initial.log
f7445244cbdbe4409e92306ae419bc172041e39c106856533fb239511c19f1b7  audit-objects.log
7760d2c209705e1f72cc25e9abb3e8bc6b83f4d4dbc985dfcd0b713b622fb530  audit-objects2.log
dcb81ffab93b93df369d777b88965460d1de5a0e9fc673e478c1ac2a9ab98c2a  audit-objects3.log
ca6d56eb59424369c8c6dad9167bf07f0d167f4dbbb3a3c51dcaebfb31bbdfb7  audit-final-test.log
96a39a713c9f98e736cecd401e3f8c8f76866704548ea74b010be4b779378719  audit-count.log
a127d0c29987d1a47e6768678650796f426ea93ef9f289efe3c7a3dc7a2a56b6  audit-final-build.log
```

## 主仓最终树独立复验

在已部署五真实程序核对之后的源码树 8a4a62f5d0bb31bccf7c24f815b73b1bd924c98a 原样应用六文件补丁，最终树 f7045f6cd8adf3aae3429c9d391db004cb25a7c2。独立重验 160 次只读调用、7,680 个 4KiB 块读取；32 条正常已提交尚未回写和 32 条已回写尚未关闭日志均匹配预期。另 96 条为正常未提交、独立预期序号不符、已清洁态，均不报已知提交点。128 个自然观察副本的摘要不变，32 次 e2fsck、32 次日志观察、8 次 GPT 结构核对、80 次相邻文件核对通过。最终全日志 SHA-256 f38a9b258309da6cb02ea02845d2f96afffd41d75f93a9e32cd867637599dffb。没有启动来宾、授权生产写、回放或实际恢复。
