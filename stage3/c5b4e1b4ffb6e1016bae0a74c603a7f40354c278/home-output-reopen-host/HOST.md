# 3A-4 前置：离线普通 HOME 单文件输出，提交后重开与旧流冲突

2026-12-28。主仓 `c5b4e1b4ffb6e1016bae0a74c603a7f40354c278`，树 `dea91a8a7ec18969a2fc93cff9da8a4e7b64367c`。主仓未改。非特权 Debian 13 x86-64 容器，Rust 1.85.1、Python 3.13.5、e2fsprogs 1.47.2。没有设备、挂载、QEMU 或图形界面，不适用加速和截图。

**仅限宿主事务层。** 经原有 `output::stage → Writer::write → finish` 确认、写进程退出后，独立进程按路径读出的完整文件与预期逐字节相符。拒绝或放弃没有改动旧文件；旧流恢复后没有覆盖另一进程刚提交的新版。发生在发出写请求之后的故障一律未确认，不能推断回滚。未发现本组需要修改的系统源码，不勾选路线图。

## 证据边界

- 走主仓 `src/kernel/ext4_journal/ordered/home/output.rs` 及其 `disk.rs`、原有分配器、路径检查和 JBD2 八屏障；不手工写文件内容、inode、目录或日志。宿主 `Service` 是仅用于该夹具的合成输入，检查同一卷绑定、固定目标、阶段、旧身份/版本/正文、候选全文和提交时刻；只在符合条件的 Publish 后向本轮锁定的普通文件发送原库给出的整块写入和 `sync_all`。供单笔实验的数字和空标记不是凭据。未生成 D-029 记录、核准预案或 Provider 授权。
- 独立负对照直接调用原 `home_provider::Provider::stage`：单盘与双盘各两档，`Ledger::reserve` 无授权均在取锁前 `Rejected(NotPublic)`，零介质操作；没有返回假的成功锁。未运行完整提供方成功路径，特别是 GPT、实际会话、子项退出/写引用收回、第 0 次预刷及卷终验。八屏障并不包含提供方额外的第 0 次预刷。
- 完整路径还需要可信进程账本独立签发同一次已登录普通会话的当前输出授权，以及原设备所有者独立核实排他、设备身份、受限范围和持久屏障。锁定记录、回执和盘内数据均不能替代。此处既未注册写端，也未测 Shell 命令解析、实际用户进程、登录后读写、来宾重启、断电恢复或扇区撕裂。没有接入或写入已安装系统的只读 A/B 介质。

## 夹具与检查方法

1. 每组重新创建 0700 私有目录、0600 普通文件；每卷 64 MiB，单组 ext4，4 KiB 块，256 B inode，4096 inode，正常内置 4 MiB 日志，特性见 `tests/run.py`。用 `mke2fs` 制备空卷；只通过格式器标准输入预置两个根属主目录。常规和冲突组在工作区文件系统使用字节相同的稀疏空卷，故障组在临时文件系统 tmpfs 中逐例重建。
2. 用上批已核验的**独立进程**完成合成锁定首账户配置及只读重开，非手工构造 MFAC。它不与输出档混编。A 写 ROOT 内的 `/home/sample7/report.txt`，B 仅写独立 HOME 的 `/sample7/report.txt`。B 只在制备期允许新建测试 ROOT 上的账户配置；随后立即改为 0400，输出和复核均只读打开 ROOT。逐笔比对该 ROOT 整卷 SHA-256，写入和同步计数均为 0，底层 `/home` 仍空。A、B 的 120 字节锁定记录在正常检查中均保持原样。
3. 每次打开均核对所有者、常规文件类型、模式、长度、单链接、原文件身份，禁止跟随符号链接；按 ROOT、HOME 顺序获取非阻塞排他锁。测试进程之间不继承卷句柄或内存。实际 `catalogue::execute(Read)` 和 `home::lookup` 核对锁定账户槽与主目录；这两个调用不返回用户文件正文。独立 `debugfs` 默认只读，按路径 `cat` 比较全部字节，`stat`、`ls -p`、`blocks` 核对 1000:1000、0600、单链接、大小、inode、代次、版本、时间与不变映射；另只读比对文件数据页及零尾。更新时原库的 Publish 还检查上一次提交的正文与版本。外部工具不等于 Meridian 用户态读文件接口。
4. 每笔确认、拒绝或放弃后皆在新进程重查，并对每个卷执行 `e2fsck -fn`，比对检查前后整卷 SHA-256。冲突组先让旧进程完成暂存并释放所有卷句柄，再由另一独立进程成功提交。旧进程重新按固定身份取锁和复核，使用晚于新提交的合法时间请求关闭。两进程不并发访问介质。

## 结果

两布局 × 宿主 O2（含溢出检查、调试断言）与 Oz。UEFI 仅编译库。统计不重复计入初跑，不把元数据复查、配置进程、负对照或验盘进程当成输出提交。

| 组别 | 确认 | 写前拒绝 | 放弃/丢弃 | 写后未确认 |
| --- | ---: | ---: | ---: | ---: |
| 工作区常规 | 24 | 56 | 8 | 0 |
| 工作区旧流冲突 | 12 | 12 | 0 | 0 |
| 临时文件故障 | 80（只为准备旧值） | 0 | 0 | 120 |

- 共 192 次独立元数据及正文复查，288 次提交/拒绝/放弃后的只读验盘均返回 0。常规组覆盖 Replace、Append 各自新建、6 B 追加至 12 B、覆盖至 4096 B、缩短为 7 B UTF-8 并清零余部、追加至恰好一页。新建累计写块 `1,2,10,11,18,19,28,29`，覆盖和追加 `1,2,6,7,10,11,16,17`。写入均经原入口分块，每次最多 256 B。
- 56 次常规拒绝包括满页追加、无新字节提交、单次零长度或 257 B、累计超界、三个阶段拒绝、同秒更新和两处首读失败；单次写失败后再次写入也被拒绝。另有 4 次主动放弃、4 次丢弃 Writer（夹具将丢弃记为 None，并非调用 finish 成功）。上述 64 次均未发卷写入或刷盘，整卷摘要和旧文件保持不变。
- 12 次交错覆盖“缺失变为已创建、旧追加遇新版、旧覆盖遇新版”。获胜事务正常确认，旧流在 Resume 后、Publish 前全部 `Rejected(Identity)`，未写未刷，以获胜方提交后的整卷摘要及正文为准。
- 另 120 次故障分别覆盖新建、追加、替换：96 次在八个真实同步调用各自返回后丢弃应答，12 次在首块写出后不确认，12 次在清洁屏障后的最终页面复读时报错。全为相应阶段的 `Unconfirmed`，由夹具持锁隔离，不重试、修复、回放或补发成功回执。其中最后一次同步丢失应答及终验读失败的 24 份样本，隔离后只做一次独立只读事后查看，全部已可见新正文，未将它们算作成功提交。

关键日志节选（计数为 ROOT、独立 HOME；不含制备和外部验盘）：

```text
tx B case=1 pid=451 Ok(Some(Receipt { sequence: 2, inode: 13, generation: 52001, bytes: 6 })) phases=[1, 1, 1] reads=[60, 325] writes=[0, 29] sync=[0, 8] cuts=[1, 2, 10, 11, 18, 19, 28, 29] isolated=false
tx B case=19 pid=551 Err(Rejected(8)) phases=[1, 1, 1] reads=[60, 217] writes=[0, 0] sync=[0, 0] cuts=[] isolated=false
tx B case=2 pid=611 Ok(Some(Receipt { sequence: 3, inode: 13, generation: 52001, bytes: 12 })) phases=[1, 1, 1] reads=[60, 286] writes=[0, 17] sync=[0, 8] cuts=[1, 2, 6, 7, 10, 11, 16, 17] isolated=false
tx B case=5 pid=641 Ok(Some(Receipt { sequence: 5, inode: 13, generation: 52001, bytes: 7 })) phases=[1, 1, 1] reads=[60, 286] writes=[0, 17] sync=[0, 8] cuts=[1, 2, 6, 7, 10, 11, 16, 17] isolated=false
B closed case=2 fsck=2x0 stable=yes bytes=12 block=1290 version=2 payload=4a1e67f2fe1d1cc7b31d0ca2ec441da4778203a036a77da10344c85e24ff0f92 volume=9e46a5b295b6fd49676bda06b3557ce9c8b7f2ea1388403c36c4c2605c9f6efc B-root=4634e70d739dba978dcbfa7588b9eb035c82c16977c7221aa7558b216089f41f
stale B case=26 pid=89 Err(Rejected(9)) phases=[1, 1, 0] reads=[120, 279] writes=[0, 0] sync=[0, 0] cuts=[] isolated=false
B closed case=26 fsck=2x0 stable=yes bytes=12 block=1290 version=2 payload=4a1e67f2fe1d1cc7b31d0ca2ec441da4778203a036a77da10344c85e24ff0f92 volume=9e46a5b295b6fd49676bda06b3557ce9c8b7f2ea1388403c36c4c2605c9f6efc B-root=4634e70d739dba978dcbfa7588b9eb035c82c16977c7221aa7558b216089f41f
tx B case=48 pid=643 Err(Unconfirmed(Clean)) phases=[1, 1, 1] reads=[60, 233] writes=[0, 17] sync=[0, 8] cuts=[1, 2, 6, 7, 10, 11, 16, 17] isolated=true
B forensic-only case=48 isolated=yes bytes=12 visible=new confirmed=no
tx B case=59 pid=866 Err(Unconfirmed(RecoveryFlag)) phases=[1, 1, 1] reads=[60, 217] writes=[0, 1] sync=[0, 0] cuts=[] isolated=true
tx B case=60 pid=886 Err(Unconfirmed(Verify)) phases=[1, 1, 1] reads=[60, 235] writes=[0, 17] sync=[0, 8] cuts=[1, 2, 6, 7, 10, 11, 16, 17] isolated=true
provider pair=false reserve=1 grant=none Rejected(8) lock=0 io=0
provider pair=true reserve=1 grant=none Rejected(8) lock=0 io=0
total {'confirmed': 116, 'metadata': 192, 'fsck': 288, 'abort': 8, 'rejected': 68, 'uncertain': 120, 'isolated_readback': 24} OK
```

## 复跑

在全新私有工作目录、非 root Linux 环境运行，`tests` 指向本批已校验脚本的绝对目录；`src` 为上述主仓提交的干净检出；`tools` 为已独立核验的 Debian trixie amd64 e2fsprogs 1.47.2-3+b12 前缀，含 `usr/sbin`、`usr/lib/x86_64-linux-gnu` 和 `etc/mke2fs.conf`（配置 SHA-256 `c998d64f9b58c2235186f8ee75ba602d1fdb2991d94695fd687ab0e8096b6727`）。需 rustc 的宿主和 x86_64-unknown-uefi 目标库。常规/冲突组在当前工作目录内新建临时子目录，故障组使用系统临时目录。新格式化卷的摘要可能随运行变化，比较的是各卷在操作前后是否按预期保持不变。

```sh
set -eu
umask 077
base=c5b4e1b4ffb6e1016bae0a74c603a7f40354c278
test "$(git -C "$src" rev-parse HEAD)" = "$base"
(cd "$tests" && sha256sum -c SCRIPT-SHA256SUMS)
seed=$(mktemp -d)
out=$(mktemp -d)
logs=$(mktemp -d)
rev=73cc29f07b94d0f03bf4b359b0971254af019a56
prefix="https://raw.githubusercontent.com/SDCOM-0415/MeridianOS-archive/$rev/stage3/$base/locked-first-account-reopen-host/tests"
for name in build.sh reopen.rs; do
  curl --proto '=https' -fsS "$prefix/$name" -o "$seed/$name"
done
# build.sh 先按固定 SHA-256 核对上述两件，再独立构建首次配置服务。
bash "$tests/build.sh" "$src" "$out" "$seed" >"$logs/build.log" 2>&1
bash "$tests/denied.sh" "$src" "$out" >"$logs/denied.log" 2>&1
for mode in stale normal faults; do
  /usr/bin/python3 -u "$tests/run.py" "$tools" "$out" "$mode" >"$logs/$mode.log" 2>&1
done
/usr/bin/python3 "$tests/summary.py" "$logs"
```

## 日志 SHA-256

本轮未发生非预期测试失败。预设拒绝、主动放弃和写后未确认均已按各自结果核对，不当作成功写入。初跑在增加旧流对照前执行；加入对照后全部重编重跑，统计只取最终一轮。完整日志仅留摘要。

- 初始配置夹具校验、独立编译均通过：`7c660ca065456fc8e5496b86bcde0a821230982660853a5ae0fdca16f138201e`、`69b28e29d101c97f4b9fa95b5b62bb5c34025006539bf692056c6f1f6d8f51de`。固定提交 raw 两件另行复核一致：`59be5dd198986d5c378b60b4c1c484bb464cd6e207d480e4e26c314af9994fd8`。
- 初跑及最终独立编译通过，日志相同：`a24b96618defaceb257b8ed75c4eeb044b7c0a09f3bca841e3a4a1fbdeadd378`；四项提供方拒绝及两档 UEFI 库编译通过：`68f6a00a217bee7b4e0ff7f0a7535932b80ffc69b6c9ae6975cf756e61d94d2e`。
- 初跑常规、故障控制符合预期：`9d79c2df0fd464e586123a8e51f572560fa5c213b0b2367467ca32b535892d0d`、`d7aecf71f37aa6be3248579ba261baebfd3a4ab7ac209def7dbe35831749d6d0`。
- 最终常规 88 笔：`aab4e65168d7e4a09a3a3a80d65f928a3ea8ada8133e6ea528bd8ada83aaab51`；旧流冲突 24 笔：`8650f11d9ae6446ed4a5b07f61b9764d98df33a205890e8ac1e3a2634d31e96a`；故障组含前置写入 200 笔：`37722ea7838ad8dd6f5b6bc1562d1669a6b579966d779cd6a66cc673a967a3a1`。三组全部符合预期。
- 各组去除 PID 后对照两种优化档的事件、状态、计数与汇总通过：`9499a58506815f0bf9d3ac74ba08457c2520a97795f057a992c042c551d4b952`。

## 集成侧独立复跑

从干净主仓及已校验首账户脚本重建全新测试卷，独立重新执行常规、旧流冲突、写后未确认三组以及 Provider 缺授权对照。归纳日志与上游实测逐字节一致：SHA-256 `9499a58506815f0bf9d3ac74ba08457c2520a97795f057a992c042c551d4b952`。常规、旧流冲突、写后未确认的完整独立日志分别为 `5b6ba8f01f5ce9e9e8f5a4d7966445579c27bddc8cef2ef5c4e6809f5fe8ee6a`、`5e39f9f1538d3e4d5244c20abc8af9970ea85a69816ca2ffef9150008f5e04b0`、`1f6b19b1eea8f1ad96cd3f2f463b3f59c5ee5916f883824af9212f9c1d297334`。未改主仓；不加入来宾或真实已登录提供方的判断。
