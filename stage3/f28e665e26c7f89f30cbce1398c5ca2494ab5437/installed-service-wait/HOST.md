# 3A-3 挂载/设备服务：控制接收的停泊与重查（宿主）

2026-12-27。主仓基线 `f28e665e26c7f89f30cbce1398c5ca2494ab5437`（tree `10c16068a22bd5528895d66d59799dff0db2b706`），测试候选 tree `73732ddc1a1b539e07d805b001fc5d24cfd5475f`，只改 `src/kernel/installed_child_io.rs`、`docs/installed-init.md`。补丁 SHA-256 `f49c901d6bc37a20881b60de45fcc5de4f6602628a90fd1a17cd659dd4353c6a`。

**仅宿主通过，不能由此断言来宾超时已修复。** 未启动 QEMU 或真机，没有截图。未验证真实硬件时钟、固件、磁盘/VFS、实际任务切栈、登录或持久化；不据此勾路线图。

## 环境和命令

Debian 13 Linux x86-64 隔离容器，无虚拟机加速。Rust 1.85.1，GCC 14.2.0（C17 -O2 和 UBSan，不恢复），Clang 19.1.7（C17 -Oz），C/Rust 警告作错误；宿主 Rust --test、overflow-checks=yes、O2 或 opt-level=s。实际执行命令（独立测试目录，临时夹具不是主仓构建目标）：

```sh
bash qa/objects
bash qa/suite final old-gcc new-gcc old-clang new-clang new-noauth
# 单例复核示例
CASE=213 timeout 8s final-new-gcc/test --nocapture --test-threads=1
```

测试方法：每例一个独立进程，宿主串行控制各 actor 的 park/wake，每个控制台回合调用产品 `io::poll`，核对至多处理一个最早未答复流水号。真实 Rust 进程账本、20 项槽表复核、Registry::step、单向 IPC 及 IPC 核心；独立计数，不将回调次数换算成时间。用固定合成部署、内存内只读观察记录替代存储；任务、调度、用户内存、设备、授权源、VFS 释放和父任务调用序列为测试夹具。服务例实际链接 `service.c`（MRD_STORAGE_ELF）、`mountd.c`、`deviced.c`、SDK bytes/start_data；从各自 D-028 C 入口执行，系统调用适配器在宿主转接，非 Ring 3。额外的 new-noauth 为进程/Registry 关闭 os_installed_authority 分支，IPC 核心对象仍导出该接口。

## 关键结果

- GCC 和 Clang 各自对原版跑 75 例（0、4、167–172、200–266），候选跑 264 例（0–196、200–266），额外候选分支 264 例；通过数见下。相同例子跨档复跑，不相加为独立场景。
- 200–205：每次仅让一个有限期空接收在 32 个控制台回合中等待。原版每例选择 RECV 32 次、空唤醒 32 次；候选只选择 1 次、空唤醒 0 次，仍跑 32 次存储轮询，仍每回合检查授权与用户跨度。挂载 BIND 前、绑定后、运行期等 STOP 的父身份/槽回调总次数依次 1452→748、3564→1496、3564→1496；设备为 2156→1452、4268→2200、4268→2200。
- 212–217：单调虚拟时钟 100 Hz，tick=100 时 init 发起有界 READY 等待（截止 600）；在 BIND、READ、READY SEND 三个不同边界分别安排一个空接收后排队。服务原截止 200，199 时只给一次处理机会，下一处理机会是 200。原版先选再次提交的空接收；两种 C 服务分别返回 6（BIND 时钟）、7（READ I/O）、11（SEND），对应目标操作未新增样本。候选在 199 选中工作请求且真实触发模拟采样，在受控时钟保持 199 的剩余操作中通过验证并收到真实 STOP，每例返回 0。**这是复现指定队列次序的反例，非来宾耗时数据，亦不代表其它负载。**
- 218–266：相同输入若已在截止点、采样期间达到截止或服务恢复执行时达到截止，仍不得越过原时限；原版与候选一致拒绝。另含 VFS 释放失败、样本丢失、读后撤销、输出检查失败、投影变化、原位取消、运行中等 STOP 到期重读、真实 STOP 先于或后于 READY、挂载和设备两个 C 循环同时等待且逆序停服。核对 C 状态、采样数、交付数及 READY 位。
- 进程侧覆盖双方先后排队、相邻回合和多次空闲刷新、信号提示到达后延迟运行/取消、错误发送不合成消息、角色隔离、重复发送/接收、20 槽逐个代次变化（2 角色 × 2 方向）、前置角色或任务失效、0 期限立即轮询、login 控制原路径及流水号耗尽。各例均检查无遗留请求槽、无重复唤醒及 IPC 主体回收。
- `process.rs` x86_64-unknown-uefi 目标对象六档：除 COFF 日期字段外，非安装两档逐字节相同（text 3399 / 36337 B）。安装四档 text 32776→33291、45488→46013、68420→68927、83048→83562 B，data/BSS 无差异，未引入未解析符号变化。只检查对象，不等同整镜像或启动通过。

### 日志节选

```text
final-new-clang: pass=264 fail=0
final-new-gcc: pass=264 fail=0
final-new-noauth: pass=264 fail=0
final-old-clang: pass=75 fail=0
final-old-gcc: pass=75 fail=0
-- final-old-gcc.log
CASE=213
service=1 c_return=7 at=200
CASE=219
service=1 c_return=7 at=200
CASE=266
service=2 c_return=0 at=199
service=1 c_return=0 at=199
-- final-new-gcc.log
CASE=213
service=1 c_return=0 at=199
CASE=219
service=1 c_return=7 at=200
CASE=266
service=2 c_return=0 at=199
service=1 c_return=0 at=199
objects: noninstalled=2 identical installed=4 no new undefined
```

初次目标对象准备失败 `MERIDIAN_NATIVE_CLOCK not defined`，改用仓内 clock.asm 的 NASM 输出后通过；初次宿主夹具在 -D warnings 下因测试回调签名和未使用辅助函数报错（4 × unnecessary unsafe、2 × dead_code），修正夹具并加入相应边界用例后通过。先导轮含 5 例、209 例候选、20 例基线及 55 例 C 服务；以下列原始日志摘要，可重复的空编译输出不另存文件。无原始帧、镜像、构建缓存或整份日志。

### 原始日志 SHA-256

```text
ee27986632946eb7a4561ec3076ab5473b2dc1cca79054e1a6df7230fd013d22  final-new-clang.log
bcf36c0eb5c4d19e5c969669aa7f6a441055c70a9c3fa557d569093c2a24c3e4  final-new-gcc.log
ee0091fd4116c4778cdaeb2f7bbee3a7a3ed9b273e814b813c47a131d2b3cbf9  final-new-noauth.log
1b4a806f9f602d9dbc09ff51bc6580cdb5142cb2c10543a15312f9b557628766  final-old-clang.log
252e2ceadca1be17ad065c53aec0cddf68bf0e3ba1abb65c6789631d649ce23e  final-old-gcc.log
4648c6e1c985ac2e2d9658042c13ade924db6fce1dcb428ef8ba77ed1a9b039f  host-setup.log
0fc00350ffdbb6d6632021a9a774fe57e8fdcb00f52a938174d0eafc6a94aa4e  host-stage1.log
0eb5ff1dbad53d443a9c4b1c1905511854f1f8b2f744626c4f00346a56c38695  host-stage2.log
dc4f4b5a034234e474618dd673353f1fd0e13032c655b87888d19a7809db194b  objects-setup-missing-clock.log
0143534b53e9cd8265ff581183840041b682be4f6bddbcba92906a9a638756fe  objects.log
987c8a66f2a14d1663f52d4067e05557aefdc4e9bd99996394cd12ee101b1823  old_1-timing.log
2fcc63a6ec3999c2514e48c3e20e9aafa9561a0d74e0c5c16ebfa23c40cb92cd  old_2-timing.log
c3eaf3449d3eba4ce80b633e13c0f46c2de687cdc5dfd403411c71ca455f9333  service_1-real.log
888c6850cced1a28fc22fe5ec7cefd905746278f848ae8dc788a417a66a4d11c  test_2-timing.log
6611402e5a58e8828b65c1133bbda3fac1e9e4fe30d33b0d82457d69568e56f2  test_3-timing.log
```

## 正式安装链：前置与阻断点（同树源码复核，非新增来宾测试）

该候选只改变已有部署服务的等待方式，不改变下面的准入。主仓基线和候选在这些文件上相同。

1. `src/boot/installed/main.c` 的 `locate → register_issuer` 在发布根卷前至多登记受保护终端；随后 `os_process_boot_authority_v1`（`src/kernel/installed_authority.rs:342`）冻结提供方表，一次登记首任务和子任务来源。它不创建认证后端。
2. 五个程序和读取投影都匹配后，`inspect_programs → start_init → os_process_installed_init_v1 → launch → prepare`（`src/kernel/process_init.rs:172,201,254`）仍须通过 `source.reserve`。该调用依次进入 `reserve → Book::open → Security::acquire`（`installed_authority.rs:265,134,147`，`installed_providers.rs:84–101`），先保留并复核真实终端，再保留认证能力。缺任一项即拒绝，失败回滚。
3. `Book` 初始无终端、无认证后端。全树 `os_process_boot_credentials_v1` 仅有头文件声明和 Rust 定义（`src/kernel/installed_authority.h:49`、`src/kernel/installed_providers.rs:63`），没有生产调用点。只开 `INSTALLED_LOGIN_FILES` 也不会登记后端。故即使离线封装、真实只读挂载、五项构建配对及终端保留全部成功，原样正式树仍会在首任务提交之前拒绝；不能从该路径实测进程内 READY/STOP，更不能把拒绝、静态配对或宿主结果当作启动通过。上述为源码判断，不是本轮来宾观测。

### 最小正向对照前置（未满足，不放行）

- 仅在后续**同一个经独立审定的源码/构建组合**上，保留两份干净对照：一份原始队列，一份仅替换本批等待逻辑。终端与真实生产认证后端必须在授权者冻结前完成正常登记，绑定同一挂载代次、受保护终端、固定 logind 和 Shell，并能复核、撤销、解绑、回滚；两份构建均不得模拟成功或借用宿主测试方。没有正常生产接线则止于此，不能通过删除检查进入下一步。
- 安装服务档保留默认 `EARLY_ELF=1 EARLY_RUN=0 EXT4_PROBE=1 IPC_ENDPOINTS=1 SERVICE_PLAN=1` 和 `PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 INSTALLED_AUTHORITY=1`。若使用树内专用 PS/2 终端，还要求 `PTY_PAIRS=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 INSTALLED_PS2=1`，构建前由独立批准方提供匹配的板型及目标绑定。这里只列构建前置，不代表这些开关足以启动。禁用内置时钟/等待诊断，不临时补登记、不启用可写 HOME。
- 每份构建单独审定内核、早期镜像、八文件 MRDSYS（含五个固定角色）、预分配卷标识及 D-029 计划和封装收据。内核变化会改变清单及封装绑定，不得共用旧清单、旧封装、旧收据，不能从待测卷或产物摘要自行认定批准。若缺独立来源，不制备或启动该验证件。
- 条件齐备时才能由主测试方以隔离合成只读盘、无键盘注入、无凭据输入、相同板型/时钟/内存/TCG 及双固件对照。分开记录挂载发布、程序配对、首任务已调度、服务 READY 或首次失败，保留原绝对截止时间；核验无写入/刷盘。没有独立的请求级证据时不归因于某次 READ，更不声明登录或持久化。

## 独立复验

同一 f28e665 干净 Git 导出，独立重新应用候选并核对完整树；运行 `bash qa/suite independent old-gcc new-gcc old-clang new-clang new-noauth` 全通过（75、264、75、264、264）。完整日志 SHA-256：

- `independent-new-clang.log`: `ae9d49f28941a85d2e421f1009e1ddb67c4becb0c577a0ea09d8ec5f128dacfe`
- `independent-new-gcc.log`: `0242b07f88bf67a9ffaf14b546a2d368193cd2e0cfc4d345d8a0d3a43b4a4eda`
- `independent-new-noauth.log`: `fa25ef51ae267bb6fc426f174133db3eab61013eda92b43316ab9c88442874c9`
- `independent-old-clang.log`: `6bdea9809e3b4814ba9086e00018bb461b5ec72237d38fc560d2fa36c6093b92`
- `independent-old-gcc.log`: `a8a99435e0ba3142716b9635b2a1a0e985e500e6af3a48371f50c9f23150ef38`
