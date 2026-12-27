# 锁定首账户：独立预约卷的离线验证

2026-12-27 UTC。主仓提交 `ee69cdf2f690af7f67b302cae17445c208db7125`。主仓基线 `d87c5ebfb72cd9710aa0cd9f7684959d9dc00e3f`，候选树 `5257f870f600f233354498627b393d423e6c9da7`。同一补丁应用到 `3bc0e089093a1531e489f83d4dd7bf1a9b815fc2` 的干净检出，树 `33b930f7308cb4ee19a606ec268d15af1487ba50`，`git diff --cached --check` 通过；上游差异仅为服务收件与其主题文档。补丁 SHA-256：`00308327bc6fc71f5114b105aedd3737d1e36ad09d21a07e6840927e9b8b8088`。

环境：x86-64 Linux 容器、非特权 UID 1000、Rust 1.85.1、GCC 14.2、Python 3.13.5、e2fsprogs 1.47.2。只用合成安装视图、独立的模拟授权源和新建的未挂载 24 MiB 普通文件盘，控制卷和各目标卷分开。不接入真实授权、设备、用户资料或口令。未启动 QEMU，无加速或截图。

## 结果与关键记录

- `make check` 检验固定缓存 11 项，5 个宿主程序、23 个 Python 单元用例通过；其中固件相关输出仅为命令测试。独立 Rust 库 Linux、UEFI、none × O2/Oz 共 6 档通过，开启溢出检查；文档的 UEFI 编译选项和新增 3 个链接通过。UEFI COFF 默认、DATA、Live、部署存储、原账户库、原槽、关闭适配器 7 项与基线分别同字节；关闭适配器无外部符号。11 个特性错配按预期拒绝。
- O2 宿主 415 个动作（含两次内存覆盖层基线），Oz 复核其中 413 个普通文件盘动作。**各档** 1,288 次文件同步调用，58 次阶段末 `e2fsck -fn`，8 次独立 `debugfs` 复核锁定记录与 HOME。控制与目标的 MFAC v1 全文一致，受保护目录归属、创建标识和三项代次正确。
- A/B 各实写 62 条连续预约、逐条只读重开，覆盖同表及跨表分配，各计 1,972 块控制写、496 次屏障，目标卷摘要不变。0、63、255、跳号、重号、错代次、碰撞的号段或时间、旧项、位宽溢出、错卷、过期视图、缺失授权、双源不符、Live、保留目录均拒绝。每次调用后再次交付同一对持有者，没有新增读写或授权活动。重新独立核准的有效挂载代次可以只读复核最后一项。
- 控制卷提交屏障真实同步后模拟丢应答，双侧隔离，目标零写；独立只读检查见 `needs_recovery`，重开和追加拒绝，未修复。最后清洁屏障同步后模拟丢应答，同样隔离，目标零写；经独立核对的清洁副本重开仅证实 `Spent`，不能重复追加。目标阶段分别停在待提交记录、目录建成后，重新独立核准的清洁副本只补缺失步骤，不再写控制卷。
- O2 另行注入 **3,769** 个覆盖层故障或失效点（A 1,764，B 2,005），其中 3,189 次隔离，含 645 次持有状态失效、272 次写或屏障丢确认、64 次屏障后回读损坏。覆盖两布局每笔读取、写入、刷盘失败；持有状态按边界和抽样注入。控制提交未确认时无目标写。模型不证明真实掉电、硬件同步或跨卷原子性。

下列计数按 控制 / ROOT / 独立 HOME 排列。A 的用户目录在 ROOT 内。

```text
A create       writes=29/75/0   sync=8/24/0  Locked
B create       writes=29/46/29  sync=8/16/8  Locked
B resume       writes=0/17/29   sync=0/8/8   Locked
B resume-dir   writes=0/17/0    sync=0/8/0   Locked
A/B verify-62  reads=230/0/0    writes=0/0/0 sync=0/0/0 Spent
A/B early-ack  writes=11/0/0    sync=4/0/0   Book(Unconfirmed(Commit))
A/B last-ack   writes=29/0/0    sync=8/0/0   Book(Unconfirmed(Clean))
```

在 `3bc0e08` 的同补丁树另行构建 Linux O2，413 个普通文件盘动作通过，日志与首轮 Oz 完全相同。跨检出直接比较三个 rlib 和探针时四项均不同，初比对脚本未按 cmp 失败停止，其“相同”输出作废。检查见 Rust 元数据包含检出路径；对两份源码分别加入 `--remap-path-prefix="$PWD=/meridian"`，统一探针源路径并逐项严格执行 cmp，三个库和探针均字节相同。这不等于默认镜像比较。

初稿编译出现 E0501、E0503（确认闭包独占临时页过久），改为仅在调用时借出。早期故障探针在注入损坏数据时误把传输后的授权复核算作另一次 I/O，断言失败。修正探针只允许原传输后的状态检查，禁止后续介质访问，未放松产品检查。上述两次失败都已重测。

这是已有 ext4/JBD2 上的有限离线预约，不是实际签发方、生产挂载、历史审计防篡改、跨启动独立防回滚、脏卷恢复、登录或来宾持久化。可信方必须独立保证授权一次性、号段全局排他、持久上界和介质锁；不确定号段封存。Locked 不是启用账户。

## 复核

在候选树执行，Q 为独立的宿主验证目录，O 为空的绝对输出路径，BASE 为对应干净的基线检出。工具链及 none 的 NONE_SYSROOT 须已就绪。8 件验证脚本清单的 SHA-256：`551215617139ee2ca702702a24f6429f8c14e9e8687019b5e69b55c47ffe11ce`。

```sh
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 check
bash "$Q/combinations.sh" "$O"
bash "$Q/test.sh" "$O/x86_64-unknown-linux-gnu-2" "$O/trial-2" matrix
bash "$Q/test.sh" "$O/x86_64-unknown-linux-gnu-z" "$O/trial-z" cases
bash "$Q/config.sh" "$BASE" "$O/off" "$O/x86_64-unknown-linux-gnu-2"
```

完整日志仅留 SHA-256 和结论：

```text
28862b8ea29f2d33a6f8cfc256f9cb6fb5b0e12eed4395b428c85b9bf52b75c2  make-check PASS
e17e5e81c4905a2df91c8df33f12f83e3b6af952db0065f922b19a661f0a9077  six-configurations PASS
3aa972ed51cd9e0fc862cfa9dcf215ba731933f3783b1f4ed7f97c161ab50d84  config PASS
bdd2ede46e680cc5f9ee5822436eb9eb115fe7794590a070245ac14a3bc62ea4  docs PASS
9cf5771929c8d3b586f5308b5130b4e63792b0f6310494b46240d111dbd0002a  O2-full PASS
4fe00fb1cfbcd6f397ebe1d844baa0b2a291c89edf1e6bae3cd71d158c90a4b7  Oz-cases / 3bc0e08 O2-cases PASS, identical
af9befd1c38b4033bdfb479c95947f8cc83cd5e40593421b0d4d0e61f0c28c13  3bc0e08-apply PASS
91ac08b2b40983181401df7a5504de91018fb73946e6433e8074e483ebe751ad  cross-tree raw cmp FAIL, unchecked summary invalid
566bcdb7c10d30caa1fa5d135913ca7ac13ab737007c21f13052c556013578d3  remapped strict cmp PASS
c230f47396d2e59606dd7b6ec6466b88e2ef5271a95b88c774866b9c68ef6fdc  draft-compile FAIL, superseded
37bfb1f1b09bbe10bfa10b1c3458f61f507198309beb9b64e90429faf51e4e82  draft-probe FAIL, superseded
def3b9cb915a97d685a3a7dc5698a06752ec2832c0a32f1696cc0e340b9f255c  initial-cases PASS, superseded
```

主代理在交付树复测：宿主完整矩阵结果同上；另复核 7 项默认关闭 COFF、11 项非法组合拒绝（完整日志 SHA-256 `3600a6c4e69cd3eb0e73793ad04a9994cc887bc3bdb2f910b48eb0d68d2f2c37`，通过）。默认 4 个构建镜像与基线逐字节一致（完整日志 SHA-256 `ac17379d1068ec125e723c01c13de79e8d61c6a1d248fbce9391fe4fb979b41d`，通过）；未启动来宾。
