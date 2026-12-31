# 固定 logind：就绪前 184 B 只读交接

- 日期：2026-12-31 UTC。主仓：`2cb28d22c96abac12218d9f17a618f187ceddfba`，树 `96194f932c083e4aedeac47ed09a7666588b934c`。基线 `22504834b79a1edd26bb6618adb4df6dc7025528`。
- 环境：隔离 Linux x86-64 容器，Rust 1.85.1、GCC 14.2.0、Clang/LLD 19.1.7；原生宿主和交叉链接，无虚拟机、加速器或图形输出，无截图。
- **结论：固定进程读取与拒绝路径通过。没有真实登录。** 实际入口可以取得并校验内核交接帧；没有受限认证和清理提供方，仍拒绝开通。成功读取不等于监督者收到登录服务 READY，更不等于登录成功。未运行真实部署、固件、调度器、硬件系统调用、磁盘或终端，不能证明真实挂载首次 READ 在限期内完成，不是路线图验收。

## 复现

在主仓源码根目录，用独立的空构建目录或干净源码副本分别执行。需要 x86_64-unknown-none、x86_64-unknown-uefi 的 Rust core 和仓库工具链。T 指向本记录所在目录。宿主夹具只链接目标对象，**不在宿主运行裸机 ELF**。

```sh
p=1  # 另一份干净源码中 p=0；只切换 RDSEED / WORKER 两项
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 \
  NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 INSTALLED_AUTHORITY=1 \
  INSTALLED_LOGIN_FILES=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_TRUST_RDSEED=$p \
  INSTALLED_LOGIN_WORKER=$p installed-login-owner installed-root-base
# 以下在 p=1 的构建后执行
bash "$T/check.sh"
CC=clang OPT=2 bash "$T/host.sh"
CC=gcc OPT=1 bash "$T/host.sh"
```

## 宿主结果

1. `check.sh`：GCC 和 Clang 各编译 UBSan C 夹具，链接原 `native.o`、SDK 字节与启动记录对象、logind 和 first_account 静态库。用 SysV 适配器合成响应，覆盖参数、PID、INFO、句柄冲突、普通能力、未知高位、短读、超长、错误带值、角色与布局、坏 UUID、单调时钟、连续 AGAIN、停止、超时和失联。每布局 49 个控制场景加 144 个逐字节单比特变异（不把 40 字节代次区内随意变化视为必然非法）。两布局、两编译器共 **772/772**。100 Hz 下 500 次 AGAIN 都有实际的模拟等待，所有读取保留首次的绝对截止 577，没有续时或忙循环。遇到未前进的等待、回拨和过期即停。
2. `host.sh`：同一裸机 Rust 入口通过宿主适配器，将 INFO、READ、RECV 转入内核真实子服务分派、IPC 和 C/Rust 只读借用。实际执行存储两角色的读取、发送和父方接收路径，发起者为夹具而非两份存储 ELF。设备清单、ext4 回调、受信来源、任务/用户地址空间、时钟、调度、PID 与诊断输出是模型。A 根内 HOME、B 独立 HOME，每档每布局 28 个独立进程；Clang/Rust O2 与 GCC/Rust O1 合计 **112/112**。链接到宿主模型的裸机对象不随内核测试优化档改变。
3. 父等待绝对截止 500，进程首次取时 10、频率 100 Hz、本地上限 510。父未进入等待时先得 AGAIN，原接收通道等待至 11，随后仍以 510 读取；内核另按原父期限约束。改变父等待编号或期限、失去租约、卷不匹配、停止、交接丢失等均不能开通。所有场景检查角色 5 不调用 SEND，父方未收齐三项 READY（就绪掩码保持 3，非 7）。完整交接后 INFO 不再提供 READ。

关键输出（B；A 成功样本 samples=1，B 为 2）：

```text
layout=2 scenarios=193 including 144 mutations; fixed deadline, STOP and no READY/SEND/SPAWN: PASS
case=0 exit=5 read=1 recv=2 samples=2 copied=1 role5-send=0
case=1 exit=5 read=0 recv=1 samples=0 copied=0 role5-send=0
case=12 exit=5 read=2 recv=3 samples=2 copied=1 role5-send=0
case=24 exit=6 read=1 recv=1 samples=2 copied=0 role5-send=0
case=26 exit=10 read=0 recv=1 samples=0 copied=0 role5-send=0
case=34 exit=6 read=1 recv=2 samples=2 copied=1 role5-send=0
case=36 exit=10 read=1 recv=2 samples=2 copied=1 role5-send=0
case=70 exit=5 read=1 recv=1 samples=2 copied=1 role5-send=0
```

0：完整帧，无后端；1：缺会话来源，未提供 READ；12：等待父方后一次成功；24：父期限已到；26：预先 STOP；34、36：复制后到期或 STOP；70：复制后丢失成功答复，不能重读。以上均为预期拒绝，不是认证成功样本。

## 未封存产物与复核

静态 logind ELF 16834 B，只有 R、RX 两个 LOAD 段。独立复核验证最终 517 件路径、模式和对象；`check.sh`、Clang O2 `host.sh` 与主测日志逐字节相同，不重复计数。两次早期工作线程开启档同源码构建的五个程序逐字节一致；未封存 PE 838656 B，差异限于 CodeView RSDS GUID 的 8 字节。scheduler.obj 的 48 个非调试节、重定位、符号与字符串一致。未证明不同工作目录的 PE 字节可复现。程序 SHA-256：

```text
c59d7578fdf6024cf86fc0d0ce33cd4ab22508be9ed6eb76d9ea8415b9de67f3  init
c9f30d1ef19f79209bde4645f41a47d1bfe76755b058b62fc23f23efaae8eaa9  mountd
8cb88de7388e9e346b20c4f08acc20858dda41a88130c05321aa27de9e609162  deviced
43f2b2dfa8072c044ce8da630e7a5d452f4e1db5bbc859b81a1178bf418cf8b3  logind
504ed33f21ab3c117c4effc60fbe6a634fcafee0ffc5b60369cab78756162a26  mrdsh
```

最终树的两份干净副本均链接成功，五程序与上表一致。未封存 kernel.base（不作批准值）：

- p=0，700928 B，`dcd28842805675b9e0ee30063ae073d9a0df14e04861d2fe574272e5de32b39d`。
- p=1，838656 B，`8454ae5c6e10e5a70cc846eb8aedf779af94eb4ecf23dcefbe12461ab3100195`。

## 失败、修正与日志

- draft1 链接失败：`ld.lld: error: undefined symbol: memset`。184 B 帧清零需要该符号。按同版 SDK 在裸机目标显式绑定 `meridian_memset_v1`，draft2 通过，不引入宿主 libc。
- host1 夹具失败：场景 39 在初始 RECV 即提前注入时钟变化，触发 `r.d == WORKER_END` 断言。改为到 READ 才注入。host2 运行环境未装入工具链，`rustc: command not found`，未执行测试。
- host3 夹具失败：场景 40 改动模拟父等待后未归还原始记录，触发 `process ownership lost`。在内核拒绝返回后、外层父交换恢复前还原原记录，不改生产检查。host4、host5 分别为改正后 Clang O2、GCC O1 双布局通过记录。

完整日志 SHA-256（只保存摘要及上面的关键段）：

```text
0bd47a77243159c3ff832ebe154b5ce54ae905eb6ea440861c7400339fc2da5d  draft1.log
1c8123e752b4be82228498d8dde84bbf2a3c7d76884a8778de85b751dd0de8da  draft2.log
addadc661a7ecef510a5cfe18cbaf8f08009862d1137ed884a92341d0156f252  entry1.log
cec804f518d000376357a26896e5b74ae7997f66656670125b2a3d1f2b7b2b5d  host1.log
a805aa5b59d17675697215f6e5b6681b08d47dd578d6c6744ab81a48b5443370  host2.log
200ceeff27d2de36084d1240eb525945030e028fa1e514ea376211fcae4c49cc  host3.log
9b2b224a93fbb1ed78bf060abd71ffd8a9f75e4df933652460a76a588906bc35  host4.log
0e0a9fef79882c617f690991cf2e129bc9afad82442350c047ef0415ed97bae6  host5.log
4dd662eb7e48662673abe3c6399a93122822afe0c907dac612c08f0d6ea9d93d  off.log
364a50f89d6a41597ad637bcc002e4dc1b9e655534ed4dc7ccbc42762ba57269  on.log
bc1c1c55f7bbbfbc65f505c8cbd03b396019d5239dace57a9974db0f9e268996  build-compare.log
69c43715779cec86532d783db7f373732ddedf8cf4fab3ab2394bf8d21a857f5  final-blobs.log
5439207a8e74dde5a65ca7e7a28c7fb6d3b607a122a9097f7bdd54a4c6753ebd  independent.log
addadc661a7ecef510a5cfe18cbaf8f08009862d1137ed884a92341d0156f252  review-entry.log
9b2b224a93fbb1ed78bf060abd71ffd8a9f75e4df933652460a76a588906bc35  review-kernel.log
```

## 根代理与恢复后的 Persistent 终审

- 6.3 Astra Persistent 在相同冻结树重新干净链接未封存开档内核，838656 B，完整日志 SHA-256 `206de55ede75c2ec94fae0e48a059831871e56d4ea507cefd97ef428ac8b6ba3`。入口 772 例和 Clang 内核联测 A/B 各 28 例复跑通过，与正文日志完全相同，不计入重复数量。
- 另外在宿主夹具的临时副本用 `patch -p0 < generation.patch` 后，仍从主仓根目录 `bash "$T/check.sh"`（T 改为包含补丁后夹具的副本）。错误代次 14 项×两种布局×两编译器，共 56/56 按预期拒绝（退出 8、无 READY）；完整日志 SHA-256 `fc54f3a3737c84f80b7f8e0f96ccefe4ae5cd7f765f0ac0360aa19b0f4254675`。补丁只改宿主夹具。
- 根代理重编最终开档，838656 B，五程序与上表相同。完整日志 SHA-256 `f54175337537d05b5fe571bda177d7a09cd18e9806fd1ea12d65d0a079a88c76`。另跑 `CC=gcc OPT=1 CASES='7 8 35' bash "$T/host.sh"`，A/B 共 6 例终端或凭据撤销均拒绝、无复制、无 SEND。完整日志 SHA-256 `ca3da51a956b078edc4accb106d258096c1f7a8f96ed76912ad7e579e4d8332c`。独立早版的未绑定 memset 链接失败与正文一致（完整失败日志 SHA-256 `603fc319acb139e2d7fcfcdad29156a939f9bf8dbebfc79d92b5810656aa8e4e`）。
