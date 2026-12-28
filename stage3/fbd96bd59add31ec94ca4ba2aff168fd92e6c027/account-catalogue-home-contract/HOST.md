# 3A-4：易失账户目录换代与普通 HOME 名称契约（仅宿主）

2026-12-28（UTC+8）。主仓 `KSL-SERVER/MeridianOS`，干净检出 `fbd96bd59add31ec94ca4ba2aff168fd92e6c027`，树 `f4dd51b2141409ae880133c230bff29861edcd1f`。未改主仓，未勾路线图。宿主 Debian 13 x86-64 容器，Rust 1.85.1，GCC 14.2.0 + UBSan（仅 C）或 Clang 19.1.7。两种 Rust 优化级别 2、z 均启用溢出和调试断言。无虚拟机、固件、加速、介质或图形输出，故无截图。

## 复现

将同版的三个测试文件放在主仓之外的同一目录。在上述干净检出的主仓根目录执行：

```sh
bash "$TEST_DIR/run.sh"
```

`TEST_DIR` 指向测试文件目录。脚本核对提交与工作区，独立在临时目录编译并运行，任一断言或构建失败即非零退出。测试源 SHA-256：

```text
9172fdbb8de4270b66bf789e87c7c3f3b79d5c757ef4eb1852ebc6273deef3d0  catalogue.c
181398df589284254d287a8d1af8f5909e238e4c4b53adc6d4429a41330a0ea0  components.rs
558fbb3bb00361bca5d6b972d5d27f727c1f5a2b00fda8a33e04046016b33684  run.sh
```

## 结论与关键日志

四种组合均通过。以下为**每档**统计，重复运行相同向量，不叠加为不同样本：

```text
name_substitutions=83200 named_edges=11 leaf_substitutions=135168 empty_leaf=1
permutations=40320 shared_primary_groups=8 atomic_refusals=19
rebuilds=64 replacements=60872 rejected=133226 lookups=1948380 stale_lookups=40512 PASS
4/4 host cases passed; main clean
```

- `catalogue.c` 使用测试描述符、真实 `src/kernel/module.rs` 与 `src/kernel/accounts.rs`；串行宿主回调仅声明测试线程为服务上下文。用户与组为各 8 条哨兵数据，覆盖 1、999、1000、1001、65535、65536、2147483648、4294967294。8! 是固定标签对 UID 的全部模型排列，主组按另一个索引选取，另测全部行共享同一主组的 8 种情况。按名称与编号交叉核对两个命名空间、每次换代及旧查询返回值，错误只保留状态位。
- 19 组拒绝包括版本、大小、行数及零尾、重复名称或编号、保留值、缺失主组。终轮在**每次**替换失败后比较完整表头，按名称和编号重读所有在表行。持引用停用被拒绝；释放后停用、激活并重建 64 次，旧代次不能查询或替换，空表不保留旧行。这是宿主易失状态重建，不是系统重启持久化。
- `components.rs` 只调用 `src/user/first_account/lib.rs` 的 `Name::parse` 与 `src/kernel/ext4_journal/ordered/home/output.rs` 的 `Target::new` 及值访问器。账户长度 1–25、叶名长度 1–32 的每一位置依次替换 256 种字节，外加空值和指定边界；改写输入副本后仍核对原值。目录的固定 24 字节名称按首个 NUL 和全零尾判断，超过 24 字节不尝试塞入。普通 HOME 组件按显式长度拒绝内含 NUL 和保留名 `root`，叶名另按单分量规则。通用易失目录允许名为 `root` 的非零元数据及小于 1000 的非零编号；这不授予任何身份，也不将其视为普通 HOME。未从词法检查推导 UID/GID 资格。

先行版 4/4 通过（每档 1,415,776 次查询）；终轮补全每次拒绝后的旧行复核与非法、缺失查询，4/4 通过。全量日志仅保留 SHA-256：

```text
6e5bd5bc052fbc7ef27edb767a42cc54b31effe69996d4e2c04fa2d88ab27888  先行版
dcea100e0b4c5b57e550a05ad19d7276ad164a4f2fa918613af621fa675eff92  终轮
```

## 范围

对照 `include/os/accounts.h`、`src/user/first_account/README.md`、`docs/roadmap.md`、D-021、`docs/design.md`、`docs/home.md` 和 `docs/ext4.md`。未发现本批范围内的契约偏差，不改变设计。未调用账户初始化事务、授权、登录、HOME 写入或回执；未创建部署、磁盘或真实用户。未验证实际持久账户、文件属主检查、挂载、重启、登录、内核调度、启动链或用户态程序。不作为阶段条目验收。

发布复核：另一份干净检出独立复跑四档，全部通过；全量日志 SHA-256 为 `dcea100e0b4c5b57e550a05ad19d7276ad164a4f2fa918613af621fa675eff92`，与终轮逐字节一致。
