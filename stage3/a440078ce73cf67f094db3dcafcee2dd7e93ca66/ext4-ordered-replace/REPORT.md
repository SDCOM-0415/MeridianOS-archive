# 离线 ext4 单块文件有序替换：宿主实测

- 2026-12-26；主仓 `a440078ce73cf67f094db3dcafcee2dd7e93ca66`。本报告对应开发基线 `c6454a762e4e59ddfabfa833145019727207e822` 与干净检出候选树 `2106b93066d36662276631282bc7b1e791c2a5a1`；如另行集成，以该树为本次实测范围。
- Linux x86-64 隔离容器；Rust 1.85.1，Clang/LLD 19.1.7，GNU Make 4.4.1，Python 3.13.5，e2fsprogs 1.47.2，sfdisk 2.41.5。仅宿主普通文件，不接真实硬盘、不挂载。不运行 QEMU，无虚拟化加速或来宾截图；该库不进启动链。
- **通过的范围**：4 个全新 GPT 普通文件中各 8 次连续重开和整块替换。宿主真实写入并刷盘，提交点被 e2fsprogs 识别，清洁后读回和一致性检查通过。**没有**内核回放、目录创建、分配回收、持久账户、真实登录和掉电试验。不是安装、可写挂载或 3A 验收。

## 独立构建与对照

从精确索引用 `git checkout-index --all` 提取新树。执行 `git diff --cached --check`，检查两份文档的相对链接与围栏。下列命令构建独立库（第二次省去 `--target` 构建宿主库）。分别额外指定 `os_installed_system`、`os_ext4_journal_check`、`os_ext4_rsc_check`，三次均出现预期的 `offline ordered writes must be built separately` 编译拒绝。

```sh
rustc --edition=2021 --crate-type=rlib --crate-name=meridian_ordered \
  --cfg os_ext4_ordered -Dwarnings -Cpanic=abort -Copt-level=2 \
  -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1 \
  --target=x86_64-unknown-uefi src/kernel/ext4_probe.rs
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  all check build/live/bios-kernel.inc installed-root-base
```

固定工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 由 Makefile 复核。候选的 surface、boot-map、TTY、console、shell 和 23 个 Python 测试通过。默认 Live PE 1,018,368 B，距上限余 13,312 B。与原基线相同参数分别生成普通、部署 ext4 对象，另用 `EXT4_JOURNAL_CHECK=1 build/live/ext4_probe.obj` 生成 Live 只读诊断对象；三组均 `cmp` 逐字节相同。未比较完整基线 PE，未生成本批 ISO 或 USB。

```text
238a55dbfd71e32c429f4bea6a6aeedd7fb65dba84e90b5c300d7622802c329f  ordered host rlib
af46a37fed8619fe0a6f71f57387e3cf63dca1fb4b4f33f33583da13687082f3  ordered UEFI rlib
5212591c237e7a12f1150e9f14907d35949978949083e52592536f385de745ee  default Live
43f1335a42147d55b83d0446b645e0ec25d683b096a8d0bf29e284f46881ba91  kernel.base
747c7aa950da4c4f492c7a3694ba31a8e1be9560ceaf59e9bff3fba3b48b8c50  ordinary ext4_probe.rs.obj
ed1593ec8eb5f442fcc4ab3fe5cea05fd8bb5074c7720928006aa022e66e93e9  deployment ext4-system.obj
6908b6761004c5ff46f0316d432c9e52c4f3286cfd083c67e8aa6ca67e55e128  Live journal ext4_probe.obj
```

## 普通文件盘与命令

仅用独立临时目录，每例新建 64 MiB 稀疏普通文件。用 `sfdisk --quiet --no-reread --no-tell-kernel` 建 GPT，唯一 Linux 文件系统分区从 LBA 2048 起，49152 个 512 字节扇区。分区外为前 1 MiB、后 39 MiB。各次操作前用 `sfdisk -J` 及卷 UUID 检查身份与范围；整盘测试前后 `sfdisk --verify`。分区内容单独在 24 MiB 新文件上生成后写入，目录树通过标准输入提供，不修改元数据作为测试条件。

```sh
E2FSPROGS_FAKE_TIME=1798050328 mke2fs -q -t ext4 -b 4096 -I 256 -N 256 \
  -O none,filetype,extent,64bit,extra_isize,metadata_csum,has_journal -J size=4 \
  -E lazy_itable_init=0,lazy_journal_init=0,root_owner=0:0 \
  -U 82e3fe1b-1bfb-4439-8984-f424a71ede49 -d - source.ext4
e2fsck -fn source.ext4
debugfs -R 'stat <8>' source.ext4
debugfs -R 'logdump -a' committed.ext4
dumpe2fs -h committed.ext4
e2fsck -fn after.ext4
debugfs -R 'dump /home/guest/notes.txt readback' after.ext4
dumpe2fs -h after.ext4
```

位置 A 的卷内路径为 `/home/guest/notes.txt`，位置 B 为 `/guest/notes.txt`；这不是两卷同时挂载。账户目录 1000:1000、0700，单链接普通文件同属主、0600。每种位置再生成一个 `-N 512`、已有 5 个同级文件的卷，使目标 inode 落在不同的表块。宿主 Rust 驱动链接独立库，每次以新进程重新打开自己的文件，复核常规文件类型、设备号、inode、链接数、容量和传入绑定，按分区起点限制 `read_exact_at` / `write_all_at`。每次 `flush` 实际调用 `File::sync_all`。绑定代次由测试驱动提供，不是内核签发的挂载租约。

| 位置 | inode 总数 | 目标 inode | 表块 | 数据块 | 日志首块 | 每次读块 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| A | 256 | 14 | 4 | 1051 | 25 | 136 |
| B | 256 | 13 | 4 | 1050 | 25 | 126 |
| A | 512 | 19 | 5 | 1072 | 41 | 146 |
| B | 512 | 18 | 5 | 1071 | 41 | 136 |

## 三层观测

1. **写入顺序。** 每例依次替换为 12、1、4096、4095、511、512、513、28 字节，最后为 UTF-8 文本。32 次各写 14 个 4096 字节块，每次第 1、2、5、6、8、9、13、14 块之后同步。真正进入库后端的合计为 4,352 块读、448 块写、256 次 `sync_all` 成功；同步调用计时合计 2,656,541,195 ns，仅为本次观测值，不是性能指标。制盘、取证副本、外部对照读写及其同步不计入。
2. **日志识别。** 每次第 4 个屏障后、原位写入前，取该时刻分区的独立普通文件副本。32 份副本都显示 `needs_recovery` 与日志起点 1。每次 `logdump -a` 都识别出同序号的描述块、两个预期标签及提交块。相对前态仅 ext4 超级块所在块、日志超级块与 4 个记录块有差异；原位数据与 inode 表仍等于前态。日志数据副本与新内容及零填充逐字节相等，表副本与最终原位表块相等。未改写副本、未回放。
3. **最终读回。** 每次写回并清洁后再独立取分区，32 次 `e2fsck -fn` 与目标文件逐字节核对通过；80 次同级文件核对通过。每次 `dumpe2fs` 报 clean、不含恢复位、起点 0，各盘日志序号从 1 递增至 9。逐块比较前后态，仅数据块、inode 表块与日志超级块改变；两段分区外 SHA-256 保持不变，8 次整盘 GPT 检查通过。

```text
layout=A result=Ok(Receipt { sequence: 1, version: 1, bytes: 12 }) reads=136
writes=[0, 25, 26, 27, 28, 29, 1051, 4, 25, 26, 27, 28, 29, 0]
fsync_after=[1, 2, 5, 6, 8, 9, 13, 14]
Journal starts at block 1, transaction 1
Found expected sequence 1, type 1 (descriptor block) at block 1
  FS block 1051 logged at journal block 2 (flags 0x0)
  FS block 4 logged at journal block 3 (flags 0xa)
Found expected sequence 1, type 2 (commit block) at block 4
No magic number at block 5: end of journal.
PASS B 8 bytes 28 final_sequence 9 outer unchanged
PASS-ORDERED
```

## 失败与未覆盖项

前期两种布局各 5 次正常重开通过。扩展夹具时编辑脚本字符串语法有误，旧驱动把新用例名 `A5` 当作布局传入，测试程序在选择布局时 `explicit panic`，尚未打开该例文件盘；本轮未通过。修正测试参数拆分后 4×8 初验通过；上面的正式结果来自候选干净树再次执行，未把初验计入 32 次总数。

仅正常输入与成功路径。无元数据损坏、断电、I/O 中断、故障注入、魔数转义样本或恢复测试。日志可辨识不意味着可恢复。未触及旧来宾介质、安装器、Live 写策略或真实设备；未验证凭据授权、建立用户目录、持久账户、实际登录或系统重启后保存。

## 原始日志 SHA-256

```text
c1493556dd1275e1355251075898dbeb3102ac90d5f8dbb3652b783514c83c7c  pre-tx.log
1d20b1e7f7323ba400410d0c2a6889b79b00536731eb056c940f3060b0624e5b  tx-compile.log
1d20b1e7f7323ba400410d0c2a6889b79b00536731eb056c940f3060b0624e5b  tx-compile2.log
91187848f78b81075bb16a6b29962a0f486a374df069a4b87933b5a2b51e6e84  tx-test0.log
c973370bfd3038b0dd9523487d7c784245aa2f30f6a7ae672a86ecb5a233bc64  tx-test1.log
0018cf2930ead98a85cc6a6dc1b36a52db32611e9cc5748a36ae9fa1193aba04  tx-test2.log
38d3bf3d44247aad446264270181fc2f14bf7212737810fd0d2cd8b3e34abd7c  tx-test3.log
05b85533935f16e89b18d8a743cdf17f3a1a47c293a681b6d920884058ac7a3c  ordered-test.log
563e2437d184c4a40c313bfbb2c897af7258b6ea63d3dac8f793487d02b07fc9  ordered-count.log
1ea93f880831ba61963c16a2c2852a34bbf1fc75f7ea45556ebe2a7a39f0c567  ordered-build.log
```

## 最终树独立复验

在正式主仓 3dd460d393b31f8cd0383c11cb19739a0e578294 原样应用七文件补丁，得到最终树 331a3182cca5915334562463bf4da66be00a005e。首次独立运行完成宿主与 UEFI 库编译，但未配置 e2fsprogs 搜索路径，人工夹具创建前遇到 mke2fs not found（日志 SHA-256 efe45c3179c0f042c2b7883051af28bb00ab055e8cf7e0e98031fc4e34c8f352）。使用既有已核工具环境后原样复验，四个人工 A/B 卷组正常操作共 32 次，实际 4,352 读、448 块写、256 次刷盘；32 个正常提交点、32 次最终 e2fsck、80 次旁文件比较及 8 次 GPT 核对成功，完整日志 SHA-256 8fa4572a712433bf5d0726892fa90da91fb809dcd94efbada772b14204af9d56。本范围只在新建隔离人工文件上验证正常顺序, 不含生产系统写入、来宾、一般日志回放、掉电恢复或账号持久化。
