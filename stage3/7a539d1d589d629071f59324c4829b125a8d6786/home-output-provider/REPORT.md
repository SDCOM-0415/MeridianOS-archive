# 受限 HOME 输出提供方：宿主验证

- 2026-12-26 UTC。主仓完整提交：`7a539d1d589d629071f59324c4829b125a8d6786`。独立验证基线 `e8d0b636d827e375d0755ef35e693a0d40c04954`，候选树 `56082d0e28b4adcc7abcc3f5db09f7c3773a41e6`。本报告只覆盖这批源码，不代表其他集成改动。
- Linux x86-64 容器，UID/GID 1000:1000，rustc 1.85.1、Clang 19.1.7、Python 3.13.5、e2fsprogs 1.47.2、sfdisk 2.41.5。仅宿主与 UEFI 库编译，无 QEMU、硬件加速、来宾画面或截图。未挂载卷，不开真实设备。
- 结论：宿主与 x86_64-unknown-uefi 的部署记录库、HOME 事务库与分区提供方均以 `-Dwarnings` 编译通过。使用仓内 `loop.c`、`parse.rs` 及 SDK 的宿主适配器，不是来宾系统调用。独立测试台账提供人工部署、进程和会话授权；文件、独占锁、刷盘、主备 GPT、ext4、宿主 fork/pipe/wait 和重新打开是真实的。未验证真实登录、真实设备持久屏障、断电恢复、UEFI/Legacy 启动和系统安装，未改变只读部署或勾选路线图。

## 方法

在主仓根目录按 `docs/home-provider.md` 的三条库命令编译，另去除目标参数编译宿主库。使用独占临时目录：`sfdisk --wipe never --wipe-partitions never --no-tell-kernel` 为新建的 60 MiB 稀疏普通文件写入双 GPT。保留 ESP 哨兵区，给 ROOT 和布局 B 的 HOME 各 24 MiB。以 `mke2fs -t ext4 -b 4096 -I 256 -N 256 -O none,filetype,extent,64bit,extra_isize,metadata_csum,has_journal,ext_attr -J size=4` 制备卷。用原 API 准备 MFAC、创建 HOME、发布锁定记录。该准备不计入后续输出计数。

每次输出分两次重取整盘排他锁；另开的文件描述符争锁必须失败。检查普通文件类型、设备、inode、链接数和长度，按已批准范围核对所有 512 B 和 4096 B 读取、每笔 4096 B 写入。用 `File::sync_all` 预刷一次，之后核对八个事务屏障的累计写块数。每个受测调用前后分别比较目标分区之前、之后所有字节的 SHA-256，覆盖 GPT、ESP、空隙及 B 的整段 ROOT。拒绝和放弃还比较整盘 SHA-256；故障注入仅在独立可弃副本。每次成功后关闭写端，用独立进程和新打开的卷副本执行 `e2fsck -fn`、`debugfs -R 'stat …'`、`debugfs -R 'cat …'` 检查实际文件与账户记录。

## 结果

|布局|提交后独立重开通过|拒绝或放弃，零写|写请求后未确认，按预期隔离|
|---|---:|---:|---:|
|A：根卷内 HOME|4|88|12|
|B：独立 HOME|4|90|12|

每种布局先用 `echo hello > notes.txt` 新建 6 字节，再由宿主真实子项追加到 19 字节。短写分段替换后，经过 CLOSE/WAIT 暂缓重试再追加到 32 字节。每次核对 1000:1000、0600、单链接及逐字节内容。最后文件 SHA-256 为 `c18f97fd0a1e37e74476fc142ccea055c58fdcd645601c664818c3cf725d742b`。子项退出 17、写/关闭/启动失败、非预期身份或端点、代次变化、撤销、超时、未收回引用、未获锁、无真实刷盘、双 GPT 任一端不合或账户不符均未写。写请求失败、写后撤销或代次丢失、各道屏障失效和最终复验失败均隔离，拒绝继续申请。没有用成功读回推断断电保证。

```text
layout=A case=echo checks=1857 locks=2 reads=883 writes=29 barriers=[0, 1, 2, 10, 11, 18, 19, 28, 29] isolated=false
layout=B case=emit checks=1895 locks=2 reads=914 writes=17 barriers=[0, 1, 2, 6, 7, 10, 11, 16, 17] isolated=false
gate=Err(Rejected(8)) layout=B case=no-barrier checks=1222 locks=2 reads=605 writes=0 barriers=[] isolated=false
gate=Err(Unconfirmed(Commit)) layout=B case=flush-4 checks=1256 locks=2 reads=611 writes=7 barriers=[0, 1, 2, 6] isolated=true
gate=Err(Unconfirmed(Verify)) layout=B case=lost-postcheck checks=1412 locks=2 reads=675 writes=17 barriers=[0, 1, 2, 6, 7, 10, 11, 16, 17] isolated=true
TOTAL {'committed': 8, 'denied': 178, 'quarantined': 24}
```

B 在正常矩阵前后，目标之前（含 ROOT 和 ESP）、之后的两段 SHA-256 分别保持为 `1ddd25613ccfab5aacf6462233f0073e45d3bf1f867bdba8a10add9716d30c88` 和 `3f12c19820846ca2b1bd9c17f82604bf368a4e2d0fe52d12ce30058a8fe7eab9`。A 对应两段为 `5422f0ccd885f5f621ae7021526e0d85209810a3f78eb2cf51cea25863fa83f5`、`fdf7e1110c300c3234919fde49e9dec89012f8ef0d18c3dad8a0d7c57fa0245a`。

## 构建与原始日志摘要

- 早期候选第一次编译失败：`unused import: Previous`、`E0507 cannot move out of previous in pattern guard`。移除未用导入、把移动放到匹配分支内。失败日志 SHA-256 `a7d0bda642db2170f26c9c2dee4d597cf4e38b870ac151505ba828b74965178c`。修正后双目标库通过 `3a89af0196fac4091ec2b3e288e178be65392e2d27f6ca92b3640dcdf7ffdb60`，首次链接通过 `aaa8d9c2799a5998d56a51f54fd44f0d3cf07d507f32db74c49d99a41675e6cf`。
- 早期缩小矩阵 8 次提交、16 次未写、2 次按预期隔离，日志 `4529a6b80c056d673178570cdb60eb81288bf6b6d488ef6d7502d868576787b7`。随后收紧清单长度与分区区间检查，结果不叠加。
- 最终双目标与宿主链接 `0e763d06e82f55b3fe642f3d123a0ef4edcf9e9b74aaf413579563c056ec6f4d`，最终 210 例 `5c0d4a9b20f9e0ad17b873729eab545ec16869469a28b2e1520aadbee6d1204e`。
- `git diff --check` 通过。以 `rustc --emit=obj`、`llvm-nm -g --defined-only` 比较基线：普通分区对象只导出 `os_partuuid_scan_v1`，Live 诊断多出 `os_gpt_copy_scan_v1`，均无新增输出入口。分别与 `os_installed_system`、`os_gpt_copy_diag` 混编均按预期拒绝，各日志 `96c95b8f2dd5122261b6f0cd074ec5d191f07091c92dd0562f844f5c05dba27f`。两份 Markdown 20 处链接及文档三条 UEFI 命令通过；回归日志 `7e7e9493e09a135bfa649592bdc14b45da868b2e0dfd5f5dd7ce146dbbac46dd`。

## 正式树独立复核

发布树 `81161fa4f139b6e75d8ec48d9f6ad374d6ab1300`，同一源码改动重放于现行主仓并通过宿主短矩阵：8 次提交后重开读回、16 次零写拒绝、2 次故障隔离（是另一轮样本，不与 210 累加）。宿主完整短矩阵 SHA-256 `1df489ab752ef31fb5ebba2bee3e4584a792b65f04af9ed3e7f05f06480fc859`。按主仓文档独立编译三个 x86_64-unknown-uefi 库，均成功且无日志输出。此批没有运行 QEMU；不接入部署、真实设备、默认内核、Live 或普通会话，无来宾画面和持久化结论。
