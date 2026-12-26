# 3A-4 子项：离线 ROOT 首次制备和只读核验 MLPV

2026-12-26（UTC），主仓 `e8d0b636d827e375d0755ef35e693a0d40c04954`。基线 `3747e405709574919c7ce34917dac4ffeff7893e`（树 `b8f1c6e195999e8dc67b1de300c641ed56ea237f`），候选树 `b97ba50d33f04b8f266fca2b602ed7afb3f4d15b`。本次为独立宿主集成及交叉编译，不是已安装系统或阶段验收。

**结论。** A（ROOT 内 HOME）和 B（独立 HOME）均使用真实首次账户服务、受限 ext4 分配与 JBD2 事务、原版密码核验库。每盘写入锁定 MFAC，首次无覆盖制备 184 字节 MLPV，关闭后用不同有效代次只读重开。与 OpenSSL 独立计算一致，显式授权的宿主合成请求只返回一次 `Checked`，再取拒绝。两种布局再次运行首账户服务仍是 `Locked`。没有授权时，两个文件同时存在也不能登录。

**边界。** 主机仅使用本轮新建的可丢弃普通文件，未接触物理设备、既有镜像、真实账户或真实口令。宿主夹具仅模拟受信角色、预约、受保护输入保管、已启用账户、调用权限与时间；熵来自宿主 `getrandom`，不证明目标机有可信熵或安全输入。未开放生产设密或账户激活，未接真实终端、安装、持久授权、防回滚、会话或 Shell。未验证断电恢复、挂载、服务进程运行、整机镜像、QEMU 或双固件；无来宾截图。未输出或归档输入、盐、派生值、记录内容、磁盘、二进制和全量日志。

## 环境和执行

Linux x86-64 本地容器，无虚拟化；rustc 1.85.1、Clang 19.1.7、Python 3.13.5、OpenSSL 3.5.10、e2fsprogs 1.47.2、sfdisk 2.41.5。下列外部宿主驱动名仅指临时测试工具，不在主仓。使用目标 sysroot，运行 [独立编译命令](https://github.com/KSL-SERVER/MeridianOS/blob/e8d0b636d827e375d0755ef35e693a0d40c04954/docs/ext4-vault.md) 及 `make native-logind`。另按以下方式构建和测试：

```sh
flags=(--edition=2021 --crate-type=rlib -Dwarnings -Cpanic=abort -Copt-level=2
       -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1)
rustc "${flags[@]}" --crate-name=meridian_slot --cfg os_ext4_ordered --cfg os_ext4_home_create \
  --cfg os_ext4_first_slot --cfg os_ext4_login_slot src/kernel/ext4_probe.rs -o libmeridian_slot.rlib
# 同一文件另分别编译为 x86_64-unknown-uefi 和 x86_64-unknown-none 的独立库。
# host、unknown-none 各编 first_account、logind 与启用 os_ext4_login_slot 的 login_password。
CC=clang bash build.sh <主仓> <外部输出>
CC=clang bash test-build.sh <主仓> <外部输出>
NEGATIVES=1 python3 -u check.py <外部输出>/host A B
bash regression.sh <主仓> <外部输出>
bash check-broker.sh  # 额外开启只读工作线程与宿主 logind::Service 交互
```

- 首次账户、登录与凭据侧均编译主仓实际 Rust 库；密码函数使用主仓已有的 libcperciva `sha256.c` 和 `crypto_verify_bytes.c`，C17、`-O2 -fno-lto -fno-builtin -Wall -Wextra -Werror`，符号名与 `native-login-password` 相同。独立互操作检查通过 `-lcrypto` 使用 `PKCS5_PBKDF2_HMAC` 和 `EVP_sha256`，校验 600,000 轮、完整 152 字节前缀盐和 32 字节输出。每次临时输入来自单独随机抽样，不使用默认密码或固定认证值。
- 私有临时目录内每卷新建 28 MiB 稀疏普通文件，用 `sfdisk -q --wipe never --wipe-partitions never --no-tell-kernel` 新建 GPT，分区自 LBA 2048 起，长度 49152 扇区；`sfdisk -J`、`dumpe2fs -h` 和原始头核对独立预置身份。对新 24 MiB 文件执行 `mke2fs -q -t ext4 -b 4096 -I 256 -N 256 -O none,filetype,extent,64bit,extra_isize,metadata_csum,has_journal,ext_attr -J size=4 -E lazy_itable_init=0,lazy_journal_init=0,root_owner=0:0 -U <预定 UUID> -d - <新文件>` 后写入对应分区。预置根属主的 `/accounts` 与 `/credentials` 为 0700，`/home` 为 0755。
- 外层持独占锁，内层逐 I/O 复核普通文件、单链接、设备号、inode、大小、分区边界和绑定。宿主 `seed` 通过受限适配调用 `first_account::Service::create`、重开检查 `Locked`。另一个进程 `client` 做预约、制备、关闭、重开、核验。再次独立启动 `seed` 检查锁定，`client probe` 只核对引用，既不收集输入也不派生。分区外内容、B 的有效独立 HOME 在 MLPV 操作前后哈希相同。通过 `debugfs -R 'stat ...'` 检查文件属性和 `e2fsck -fn` 只读检查，共 9 次初始或清洁结果检查通过。

## 实测

| 布局 | ROOT 首次制备 | 8 次刷盘时的累计 4 KiB 写请求数 | 只读重开、互操作与两次核验共读 ROOT/HOME 页 |
| --- | --- | --- | --- |
| A | 父子不同 inode 表块，8 页 | 1, 2, 11, 12, 20, 21, 31, 32 | 648 / 0 |
| B | 父子同表块，7 页 | 1, 2, 10, 11, 18, 19, 28, 29 | 592 / 352 |

- 文件固定 0:0、0600、单链接；原 MFAC 120 字节、版本 2、inode 15，MLPV 184 字节、版本 1、inode A=17、B=16。制备后重复请求不取熵、不取输入、不写盘。只读核验既不写也不刷。
- 每个布局拒绝缺提供者、未获授权、I/O 错误、缺熵、无输入及领用后预约失效。首笔写拒绝时报告 `Quarantine(RecoveryFlag)`；另开新盘在 8 个屏障后让最终授权失效，报告 `Quarantine(Verify)`。均不重试，后者不作登录使用。
- A/B 各拒绝 30/33 项绑定或元数据变化，含锁定、缺项、部署、有效 HOME、两文件身份、租约视图、账户与密码版本、服务、终端、过期及无效期限。另拒绝错误请求、改变截止时刻、授权改变、错误属主、错误合成输入、重领、时间到期、撤销。读取失败或末次核权失败时，检查原本非零的输出区已清零。
- 另以每布局 31 个主体或尾部变化及 17 个 inode 变化逐一运行只读查找：包括 MFAC、MLPV 的格式、用途、保留域、名称、标识、代次、空哨兵、块尾、尺寸 183/185、权限、链接数、时间、所有者和祖先等。每例均拒绝；恢复正样本后整盘哈希一致且独立重开成功。改动仅在本轮夹具上进行。

另用两套新 A/B 样本提交同一真实核验代码的受限只读工作线程测试，另外 6 次 `e2fsck -fn` 均通过。外部夹具的只读登录类型不实现写入接口；驱动现有 `logind::Service::open`、`poll` 和 `stop`，不是 `open_installed` 进程入口。只有锁定 MFAC 时第一次查找即拒绝，未取输入；独立授予宿主合成身份时，提交后先观察等待，另一宿主线程使用独立文件视图取得 `Checked`，回到登录服务重查账户与引用各一次。没有真实兑换权，故 `redeem` 返回空，登录结果仍是 `Denied`，两种情形都只清理一次。没有伪造会话。

关键日志：

```text
PASS occupied not replaced; consumed=0 draws=0 writes=0
PASS reopened read-only=YES 184-byte profile PBKDF2-HMAC-SHA256 rounds=600000 salt=152 output=32 OpenSSL=match single-consumption=YES Checked=1 replay=Denied writes=0 reads=[592, 352]
PASS independent read-only process, metadata only (no verification)
PASS final authorization loss quarantined; no retry
PASS logind::Service host explicit=false calls lookup/ref/submit/redeem/release=[1, 0, 0, 0, 1] take=0 no-session=Denied
PASS logind::Service host explicit=true calls lookup/ref/submit/redeem/release=[2, 2, 1, 1, 1] take=1 no-session=Denied
```

## 回归与限制

- 文档命令和独立库构建通过。原 `native-logind` ELF SHA-256 仍为 `3a462155868b84dfff0376db7fc9d62eb092ab8dcc9646b9643ffad869b5134f`。不把新适配器链接入登录程序。
- `rustc --target x86_64-unknown-uefi --emit=obj` 后逐个 `cmp`：默认、已安装系统、日志检查、资料加资源/日志/目录诊断共四个 ext4 对象均与基线逐字节相同。独立 HOME output + MFAC + vault 同档编译通过；单独 MFAC 不导出 vault。预期编译拒绝九档：新开关单独、无 MFAC、无 HOME、混入已安装系统、日志检查、资料、目录诊断、资源或旧恢复。这些是预期的负测试。
- 用单独临时索引重放完整补丁，`git apply --cached --check`、`git diff --cached --check`、候选树、9 个变更文件的 SHA-256 以及 26 个本地文档链接均通过。环境准备首次加载宿主工具路径时缺临时变量，补齐后编译；未进入设备或来宾测试。早期在 `7d3bdef` 上的两个布局通过后，补充统一写事务的 I/O 入口及精确时限核对，重放到当前基线并复测。早期试验不计入上表。

## SHA-256

下列各文件仅列完整原始日志的校验值及结论。最终实测、额外工作线程、文档构建、四档回归与补丁重放均通过。早期宿主冒烟、变体和 GCC 14.2.0 UBSan 的 C 端复测通过，其中旧树结果不替代最终实测。

```text
af689867522ff24a2ff1489c65d37949f678997975059d6fd496afa8823ecdcb  build-final.log
e4019c96d151baca9f5b2104e2b55f2cde9c2cd1fad9be44acb0eb9bc5fa03ac  client-build-final.log
051f5054bd275aa2513eb6e3adde993b689f07dbb248e004f8fbdb352a8d9a56  test-final.log
9f95e35523ec5fa87c261b3e01bb925ee7b232bb8c511d5c0fc46d90845fd553  broker1.log
dfea5a7c1235160faa4fe41bc468b25018671dba4f0df9bb34b4943290601a57  doc-build.log
7bf8c190f889df24fad795917e34da3470d2cb1acd2a6ec1b2ea7ff5dabb68f1  regression2.log
b38979684de87c36651efabf8ed71ca19a052f7432d6829d5919904f8a7104a2  replay1.log
737f7e3ee5a5704ae361f5699531dc0c093ed111f602a26a2f1dff07cb8f5669  test1.log
a0962969d93a0964a02d1a9bb395c29a5ab890010e4df838358550adce0ac552  test2.log
2ea57a976e1c09d9b7e9acd3a1f164bf1194938f1558e28ed657e10d966e7cc0  test3.log
c8d5f8483c706e1d1e510a0fe2fc79777fc672fa2887f68514304df15d24184e  build1.log
5a2b039a07dc3b93c790aaee8c36f13d47de55f9786a018c9abf354348b818e6  worker1.log
0250b3bc73135531facdc7654aadfabba119dcb5a82b6214bbe0fd05f6590f97  seed-build.log
fbffd016f3663dbe7332220d3efb8593369a15194254c83692925a6263612fd9  client-build1.log
9118142b7e6a485ac4f5032c8002a1ebde96f3b589bdeaba10c21ac5df5fb615  build2.log
e4019c96d151baca9f5b2104e2b55f2cde9c2cd1fad9be44acb0eb9bc5fa03ac  client-build2.log
a1c4689d460433bec348a13064152f97a4892da6e59e1ac4e355d7789c1c2656  regression1.log
```

## 主代理独立复验

另行干净重放最终主仓树，核对九个源文件后独立编译 host、UEFI、无运行库 x86-64 三档，原 logind 二进制摘要不变。以新建普通文件盘重跑 A/B 的首次制备、只读重开和首笔撤回或末次核权失效隔离，四组均通过；不保存任何口令、盐、派生值、整份记录数据或介质。没有可兑换的生产会话授权，没有执行 QEMU。

| 原始记录 | SHA-256 |
| --- | --- |
| 独立源码核对 | `e0ea55704b1eb3c747b4d029142f13a9c7387082d019bb57aed6e3206ff0ab86` |
| 独立目标构建和宿主组装 | `39f9b68b0c461ea839019eeb59a75a026f7b96b3ed87767f441a1d62ea77c4b0` |
| 独立 A/B 文件盘测试 | `fd60d36c21fae576ad6ed21f6ad2418238fbe6732d49c843ec67b190dc02603f` |
