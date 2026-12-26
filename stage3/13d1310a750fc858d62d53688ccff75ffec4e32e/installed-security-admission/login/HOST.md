# 认证后会话交接至固定 mrdsh：宿主验证

2026-12-26 UTC，Linux x86-64，Rust 1.85.1、GCC 14.2.0、Clang/LLD 19.1.7、GNU Make 4.4.1。

- 独立受测基线：主仓 `4f962fad0e1fb45389f66591985109b15aaf685e`，树 `c772e0d3efe613e918fd99315b474111ea30ec75`。
- 本增量 SHA-256 `89c1f617b282a3900f5c33cbbc46b13f5057fc61aa2cfce278af216dc5190ed1`，独立索引重放后验证树 `9594326b8e82eaf5c3b1b0428070a2179e601082`。后续主线重放、其他批次组合或来宾验收不计入本表。
- **结论范围：** 受信提供者已兑换普通用户后，内核可核对当前服务与卷、保留并发布固定 Shell、交付新的三向 PTY、撤权和回收。签发者和账户数据为宿主合成，未登记到产品。无真实来宾登录、真实用户输入、密码库落盘、文件持久化、普通子程序或 3A 整体验收。本项未使用 QEMU，也无截图，双固件启动由独立整合验收负责。

## 实际执行与边界

宿主编译仓内 GPT/ext4 及 VFS 读端、程序核对、映射与复制、IPC、调度与进程账本、会话和 PTY。磁盘适配器打开隔离的普通文件（只读、不跟随符号链接），没有访问磁盘设备。人工时钟和 ucontext 模拟硬件交接；程序 ELF 是摘要、页映射、初始寄存器和启动记录的核对对象，**没有执行其中的机器码**。宿主运行源码版 init、mountd、deviced、Shell 及 logind 库。沿用基线 A/B 人工介质，核对随盘五程序；它们不是本次新增接线部署 PE 的来宾启动镜像。

测试提供方用宿主 getrandom 产生一次性输入，通过原版 login_password 的 prepare、reference、verify 和原版 logind 服务状态机，测试正常认证、锁定、缺随机源、取消、账户修订变化。只在服务仍持有已兑换结果时交付非秘密元数据。进程测试的服务身份、终端对象、账户、后端和授权回调均为隔离夹具，不是产品的真实信任根。没有默认口令，不存原始输入、盐或口令记录。

## 结果

A（HOME 在 ROOT 内）、B（单独 HOME）分别经 GCC UBSan 和 Clang 构建。每组 67 例：30 个会话场景、36 个逐字段不符、1 个旧程序集拒绝，共 **268/268**。GCC 的 UBSan 用于宿主 C 适配与链接路径，不表示 Rust 或密码库汇编也接受同等插桩。每例新开进程，未汇总重复试跑。

1. 新程序 `checked/elf/paired = 61/61/61`，为角色位图，不是数量。旧对照 `paired=17`，不得发布运行代次或首任务。
2. 正向从唯一根借入角色 1，核对 /bin/mrdsh 的三个段（含零填充）、初始栈、干净 FX、88 B 入口记录、两个参数及零环境。三个不同的流句柄，无可用服务 IPC。错误方向及无效句柄均拒绝。PTY 实际回读提示、命令回显和 `session-ok` 结果共 41 B；源码版 Shell 对 `exit 37` 返回 37，随后提交退出。每个正向进程组收回 5 项，检查工作栈、帧、主体池、模块租约和等待记录。
3. 缺授权、通用来源冲突、无 PTY、缺栈、凭据或挂载变化、提交拒绝、部分提交、提交后绑定变化、期限已到及逐字段不符均未进入 Shell 用户回合；有保留时归还一次。36 个检查包括两种所有者、地址空间和主体、摘要、服务代次、卷与三路对象、账户与口令修订、UID/GID、组、mask、委派位、会话和期限。
4. 提交后首回合前撤销，零回合、回收 5 项。已输出提示后撤销授权、显式撤销、修改口令修订、发停止、失去 ROOT 或丢失 logind 时仅保留已读的 7 B 提示，不再执行命令，5 项均收回。重交相同会话或换新会话号重复原请求均未产生第二个会话；第一次复核即失效的已消费请求也不能重放。

关键输出节选（`maps` 为首次模拟进入时通过映射核验的 Shell 数，`commit_calls` 是尝试次数，`exit=-1` 表示没有取得 Shell 返回值）：

```text
HOST layout=A case=OK invalid=0 core=0 offers=1 commit_calls=1 releases=1 maps=1 turns=33 uses=99 output=41 exit=37 reaped=5 resources=clean
HOST layout=B case=PRE_TURN invalid=0 core=0 offers=1 commit_calls=1 releases=1 maps=0 turns=0 uses=0 output=0 exit=-1 reaped=5 resources=clean
HOST layout=B case=REVISION invalid=0 core=0 offers=1 commit_calls=1 releases=1 maps=1 turns=7 uses=20 output=7 exit=-1 reaped=5 resources=clean
HOST layout=A case=BURN invalid=0 core=0 offers=2 commit_calls=0 releases=2 maps=0 turns=0 uses=0 output=0 exit=-1 reaped=4 resources=clean
PASS old file set rejected: layout=A paired=17 epoch absent writes=0
```

## 构建与复现条件

在受测源码树，使用已有 x86_64-unknown-uefi 及 x86_64-unknown-none sysroot。前者编译内核，后者编译裸机程序。显式部署档链接的 kernel.base 为 630784 B，SHA-256 `d13e9fb3741400b03b35b9400788ce1d8271b536b7b132f3ee783e6e206e07df`。链接表中存在私有登录登记、Shell 密封、Shell 活性检查；五 ELF 与夹具独立对照逐字节一致。源树无空白错误；5 份更改文档的代码围栏及 101 处本地文件链接检查通过。

```sh
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  EARLY_ELF=1 EARLY_RUN=0 EXT4_PROBE=1 PROCESS_TASKS=1 SERVICE_TASKS=1 \
  NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 \
  PTY_PAIRS=1 NATIVE_STREAMS=1 installed-root-base
# T：下列宿主适配器目录；OBJ：独立空目录；BUILT：含已核对的 5 ELF、
# native-clock.elf 及 generated 的基线构建目录；F、OLD：新旧 A/B 夹具目录。
bash "$T/build.sh" "$OBJ" "$BUILT"
bash "$T/run.sh" "$OBJ" "$F" "$OLD"
```

每次运行中每个 A 或 B 目录包含 medium.img、kernel.sealed、installed-root.v1、early.img 及 root/ 下相应五程序。不得传原始设备；不把宿主适配器、夹具或输入编入产品。下表仅用于识别实测输入，未另行归档大文件。

| 输入 | 字节 | SHA-256 |
| --- | ---: | --- |
| 新 A | 67108864 | `e49b11f5b4027b8f496fc93bc5b023840d40e04acd44da533746a2a4c318c7a1` |
| 新 B | 67108864 | `2c88fd6660aaf549c329e639eb5c41e281788cea8cc12483b9d9d6f465acceec` |
| 旧 A | 67108864 | `0acd10caef2f433ebb88bea7bb44e69a14033f44f6ae7c917b71d8009fca5b45` |
| 旧 B | 67108864 | `4f4e2630b443cebde8d29826fdca4d7c63362f449ab45a15879fe8adc6cdf7a3` |
| sbin/init | 8377 | `30117a96b6f295aa85109066d0388cb46864f83534bdffec9fee9ccda06838fe` |
| sbin/deviced | 7609 | `924175a5f0ca02eaa6342dd3afb55a0914d1ec5bc34236891bc2a4ad8f7ae724` |
| sbin/mountd | 7792 | `8fa932bb25e7f544829ad0a92609139801a8ac540ed25784de08caa625d27eaf` |
| sbin/logind | 14258 | `3a462155868b84dfff0376db7fc9d62eb092ab8dcc9646b9643ffad869b5134f` |
| bin/mrdsh | 16384 | `c7e1df58599f7c8972e01ae46937c4c7749d937ef453a97a0b42ea9dd874f11a` |

| 宿主适配器 | 字节 | SHA-256 |
| --- | ---: | --- |
| build.sh | 3626 | `519ed58b6b92892b65028822902b696df87497d82993267e39daa1556143780a` |
| link.sh | 1316 | `7b123c7fed7f3d664316941ecaf4428fca010f2f906f7b60b2041ab68b985bf2` |
| run.sh | 895 | `669289d99a592835b9c7bd575da510e1926a13d75664aff30f6833bc3375078c` |
| gate.c | 26988 | `9eb8fe2967a9a821c71df05fdaae864b1226ae7bb25875c419591f9b1735ebd1` |
| ro.c | 11308 | `e3b563cbdbb6d5c9dda9d99df681b7afa675133638960ef3725e87ed53910a72` |
| offers.h | 7031 | `7a4616359d00549d0811eda43ac8fa5930b4814cf6bd4d7e0af9afc1161a2244` |
| driver.h | 5785 | `8f25e76b344a91d7b05376b24b9d81320ebf120741e84a377183b8e9d32091ab` |
| cred.rs | 9405 | `d9a3f583e6a6dd03a8f6590dcf3ab73f8f78e1825b349450deffaa6219e9be67` |

## 全量日志指纹与结论

| 记录 | SHA-256 | 结论 |
| --- | --- | --- |
| 宿主构建 | `f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d` | GCC UBSan 和 Clang 均通过 |
| 带普通会话部署 PE 链接 | `b3d119ce74458515c6fa9b9e49fa1b966453eb2afdb6ba4a800453229f897701` | 通过，使用已有裸机 sysroot |
| 目标符号、镜像与 ELF 摘要 | `5e4d11441e5f0ce3992fe9051965b01bff8d42a56389fae49f8492e1f9ce8382` | 三个私有符号均在，五程序与新 A/B 相符 |
| GCC UBSan / A | `96604a95b4d84ac3f3ef63231c42334b00d7bbfbe75e348d6fa08dcb99f9fc7e` | 67/67，含旧程序集拒绝 |
| Clang / B | `f5c4afdff5377cf8e7764ec06eb8b1671229acea3796bedbef0316f92eab9905` | 67/67，含旧程序集拒绝 |
| Clang / A | `0fcc8568275b80b7c3fa18332b73d8a60e21d40dbea9a235d99f86f1bb600e22` | 67/67，含旧程序集拒绝 |
| GCC UBSan / B | `caaa6776f11f45798554306e308e3240aa82022117a341b15e9a1d162813d6cc` | 67/67，含旧程序集拒绝 |
| 首任务档，去掉会话、句柄和标准流选项 | `43faa5d7eb3479739c891e83da3bd58d4ac4e62c6eacad8eac26495164d7b8ce` | 链接通过，620032 B，不含三个新增私有符号；与基线整文件 cmp 不同 |
| 首任务档差异复核 | `bfcac70898a12e65a64d600c923d0f0140c2805fcb02b24550b26c50287dc0cb` | 偏移 541776 至 541783 仅 8 B 不同，为 RSDS 调试记录的 PDB GUID；其余字节一致 |
| 默认部署档，不含首任务和会话选项 | `f0b9bdd079173400ac4c01f24d7d5544b0e566a638032c5d79d5ace20e46c1d4` | 链接通过，556032 B，不含三个新增私有符号；与基线整文件 cmp 不同 |
| 默认部署档差异复核 | `6e85126bbe3f95d71a54a0b39afb07f05aa4e6fe775a1ea71ac0e9da4f938891` | 偏移 486352 至 486359 仅 8 B 不同，同为 RSDS 的 PDB GUID；其余字节一致 |

## 早期失败和试跑（不计入正式矩阵）

| 记录 | SHA-256 | 结论 |
| --- | --- | --- |
| 开发中间件 | `1ee6459435096ca706ed4a1a7f2dbb1c6126d0ff369a1bddff6513f19e5258a5` | 旧版 child-v1 的两个 IPC 声明与标准流类型冲突，采用正式 child-v2 类型后通过 |
| 宿主适配器 | `d2616883ee227c895f5355b1888c821ab3db9143e999ca49cb410bbd728fa1f4` | 无标准库切片索引检查产生未链接的失败辅助符号，改用有界取值并返回错误 |
| 宿主注入位置 | `2fe276ac41aa03588f02d425f6e2b36c88022274797ba4e4454b01c1ca4bd91e` | 旧测试在 init 创建服务时提前模拟缺栈，未到交接处；修正为只在会话交接时注入并全矩阵重测 |
| 首轮目标编译 | `4dfaf953986662c3fabeea6a8ba513a6bb464ee6c059e7a9349826d7f91ee104` | 默认工具路径缺 x86_64-unknown-none 的 core，切换本机已有匹配 sysroot 后通过；未联网 |
| 修正早期 IPC 类型后试编 | `eebf2cbd2a0a6a077ac742c4fa6d62db1f760bdabf8cb2df7d2c470fd7030ded` | 仅过程检查，不并入矩阵 |
| 早期宿主链接 | `f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d` | 旧使用方，未作为功能证据 |
| 早期 A 调试运行 | `56c204f37f47af526f23f0e868de3221ac37aea2b68ee7ddc7745440b60e7390` | 通过，非最终树 |
| 早期 A/B 正向 | `7c5e190bbac4d95e437545f680c38842a6fd0f162d36aa50ad5970aa84f7c2b0` | 通过，非最终树 |
