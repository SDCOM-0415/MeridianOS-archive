# 3A-4 子项：双盘 B 锁定首账户与 HOME 同一寿命复核

2026-12-27，Linux x86-64 独立临时目录。基线 `ea20b2188cb8bc793cb8447d9075864759831905`，主仓提交 `92c3b77dfdeae7ce83eab71e20d504bdaf790f09`，实测树 `a2d48e36617c0b16cb63128f5e88d51c6569299d`。补丁 SHA-256 `f71b9b4eff9f635546e20dc17844ce8e6abba080ee8f7931c61febf6a313418e`。

**仅宿主合成非秘密元数据、真实 ext4 只读解析及私有 Rust 库编译。** 无 QEMU、无屏幕、无设备写或刷盘。没有真实双盘排他设备所有者或外部签发方。未检验登录、启动、账户更新、防回滚、用户态、应用保存及跨重启持久性。

## 测试方法与执行命令

- Rust 1.85.1，Linux 主机和 x86_64-unknown-uefi 两目标，`-Dwarnings -Cpanic=abort -Copt-level=2/z -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1`。e2fsprogs 1.47.2，Python 3、libcrypto 的 SHA256、LLVM 19。库和配置见主仓 docs/home-pair.md。测试代码不进入主仓，本次仅归档报告摘要。
- 在独立临时目录执行本地测试脚本 `bash run.sh "$MAIN"`，其中 MAIN 为主仓候选绝对路径。脚本另建临时目录，独立编译两个 profile；仅在测试设置阶段通过 mke2fs、debugfs 制备可丢弃普通文件。设置 HOME inode 代次后用 e2fsck 刷新目录校验，两原卷均另过 `e2fsck -fn` 才开始；被测回调仅用只读文件句柄，注错使用内存或独立临时副本。每用例独立进程，不能重置内核一次性门。宿主替代的是固件记录、设备、清单、窗口与所有者接口，不是登录或认证服务；直接运行候选的 Bootstrap、SystemView、ext4 与 MRDSYS。两卷都无口令或凭据文件。
- 另在独立临时目录运行 `bash compare` 和 `python3 evidence/tests/claim.py "$MAIN"`。以 `rustc --target=x86_64-unknown-uefi --emit=asm -Copt-level=2` 输出五组基线与新树汇编并用 `cmp` 比对，用 `llvm-nm --undefined-only` 核对外部依赖；从基线提交提取 HOME 属性编解码后，与新树并行校验。这里的脚本名称为本次本地执行记录，不是仓内命令。

## 结果与限制

- 每档 1092 例：3 个合法固定样本，699 次发布前拒绝，390 次已发布后收回，145542 次合成块读取。例数含 MFAC 120 个位置及块尾三个位置分别改一字节；首轮加第一次续用的 284 次读、618 个独立核准点逐次注错；另含目录、属主、模式、版本、HOME 属性、名称、核准修订号、清单正文、重读不一致、撤销和过期。失败后不能恢复读者；后续取文件零输出，不发起新读。
- 三个独立样本分别验证首轮核准、八个原始 MRDSYS 文件的内容和余部清零、第九次锁定修订复核及自动交还。单独合法的两个改时样本在已打开读者中途换入时必须失败。核准版本变化发生在记录读取中也必须失败。独占锁按 HOME、系统、所有者顺序释放。
- 原双盘档不触及新增账户正文和用户目录块；两个未改动的合成盘和交接文件在测试前后比对 SHA-256。无凭据访问、无普通账户启用、无新挂载或写授权。只在固定读集内比较页，不证明未访问块、控制器隔离或真实持久性。
- 关闭新档时，原 partuuid、ext4、ext4 日志检查、单盘系统、双盘 MRDSYS 五组 UEFI O2 汇编与基线逐字节相同。缺少系统档、缺少启动槽、只给一侧库启用扩展（两方向）四种配置都拒绝编译。HOME 内联属性编解码和基线差分：4 种创建号 × 96 字节 × 256 取值，每档 98304 例一致。
- 开发中首次编译因 `private_interfaces` 拒绝，已将辅助函数收窄到 ext4_system。中间 O2 对象检查发现额外 `memcmp` 依赖，改用现有逐字节比较后重编。最终 O2 与 Oz 的外部内存、栈与 panic 辅助符号列表各与原档相同；Oz 仍有原档的 Rust panic 引用。未声称 PE 试链或来宾启动。

## 关键结果

```text
PASS 2 1092 Counter({'rejected': 699, 'retired': 390, 'confirmed': 3}) reads 145542
PASS z 1092 Counter({'rejected': 699, 'retired': 390, 'confirmed': 3}) reads 145542
case=base result=confirmed reads=1184 visits=42 record=0 home=0 approvals=2570 released=9
f1/r.disk: OK
f1/h.disk: OK
f1/record: OK
case=ok result=confirmed reads=1244 visits=42 record=20 home=20 approvals=2690 released=9
case=switch-home result=retired reads=182 visits=7 record=2 home=4 approvals=402 released=9
case=switch-rec result=retired reads=240 visits=8 record=4 home=4 approvals=520 released=9
case=revoke-before result=rejected reads=0 visits=0 record=0 home=0 approvals=0 released=9
case=revision-mid result=retired reads=202 visits=8 record=3 home=4 approvals=444 released=9
```

## 全量日志 SHA-256

构建 0 为初次编译失败；1 为发现额外依赖的中间版；2 为修正后编译。guard 为预期拒绝。fixture、variants、matrix 为最终轮；early 为增加同一寿命内换入合法变体之前的 1088 例回归。

```text
d87e1886d9404c1c3f95aa1b97148b24f03acfe647a528783d891409affa3b79  fixture.log
f8eec90ea8600c9e0c6bdf3beed350a7e65e506f102f6c1bdaf679f46cd2e496  variants.log
4a5def922ca3521aa0d85824bf6ac919840c798ef02ab8c23816155a7285169e  matrix2.log
abd0d268050df851d689fe44b762ccb750418302fd35d585fb93667e3e4a7f98  matrixz.log
e6be399395ca4bf3e441a7142fbec0e4f8805db3c932bb95feabf4767b865c70  build0.log
e835eca4bddf8cc1657e656164243b0a13fdedbdbf4eb5cacc1e5b0e79e8078b  build1.log
353bd5df628d7b01b81a5ee3902d8d7429874a8efb62d5621b36107082257892  build2.log
4590131dd68e22c04b1c8e95b684b0d6e60aa69d7fae58fec90bf9f103707847  compare.log
af257a50ddf2171cc7f59bb9cbf6942c91aa18a9f605455fb2a6efdcbd5ab62b  claim.log
290b3f6c0e18ed1bbeb06c4affc3986b6f921e4cf2047d09e227d9ab012a244a  guard-missing-owner.log
a978829c3d9f5e01f2a6639c79849a4da4ad686fcd8317c54708e495f9cbd7fd  guard-missing-system.log
b484d4b1841375586ab75f7c04a958eac47cc3348fec02927ef3191193c1f2fb  guard-mixed-off.log
f02fed23597401b1e5b29ab41c26e8bcb7586796cf3f7b4772a9af682c68363c  guard-mixed-on.log
d3d93a9e98c9b944e7b110815e7e16639d935f49e1d6624bc1a02eee42488b0c  early-fixture1.log
a1047bea9d3a4bba038275cf86fff7611ae0381446ee7dbcff1a3e9c9ac8506b  early-variants.log
fc4301a1a9078e9c2d6d6507db6cd52d8c09a1453e6a5f14cc9558e4b04a4fd3  early-host0.log
4fe10dead1d6d812d104e3aa733e2ce07f29208ef8bea2a12cd64a9a6328d9be  early-matrix2.log
32010f8a1cf0cf3bd7a4d2dc604e8f608c56bc0747938206a5556ee48e42b069  early-matrixz.log
```
