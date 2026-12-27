# 普通会话授权交接：隔离候选离线试链

2026-12-27，Linux x86-64 宿主。**本次只验证源代码接线、构建、字段布局和无批准时的早拒绝，不是登录功能验收或合并结论。** 基线主仓 `f28e665e26c7f89f30cbce1398c5ca2494ab5437`，独立候选树 `a732beafe7758fd26b53dce6943ce86db60927e6`，22 个路径，未合入。源码差异 SHA-256 `0a538b64f8a234a8851112ae9466ad8a40f5a983e6b4c8e4160c25f760373bf2`，独立索引从基线复放一致。与混合试链树 `72a7be8c13a816dc86512c4810782fd9f703e67e` 严格区分。

## 试验范围

- 两档都未配置独立批准（`INSTALLED_LOGIN_PIN=0`），无生效策略，不复用旧封签，不新签封，不读取输入、批准文件或凭据，不载入真实或模拟账户数据。不启动来宾、无截图。未启用普通命令 IPC、命令观测或 HOME 写入。未取得匹配该构建的独立获批镜像或会话策略证据。
- 代码来源对照：与混合树有 15 个文件逐字节相同，受信代理只移除 8 个条件观测单元。服务调度、存储、设备、监督、会话和命令等 13 个关键源文件与正式基线相同。子服务 I/O 分派只插入三处接线，未带入挂载尾部调度、端口分组或诊断。编入的许可声明已核对。
- 设计要求：已兑换的真实身份、同代服务与终端、匹配的授权、时限以及实际领袖与 PTY 都不可省略。策略 3 只允许普通 Shell，不借用程序映像；策略 7 才可能委派固定直属子进程。两项都是源码条件，均非本次实际运行的策略；没有任何样本获得生产权限。
- 两份预检目标代码均仅有一处正常返回，值为 false；无批准时受保护记录读取引用被优化掉。部署入口在启动 init 前撤销并退出。因此本次不能验证实际记录读取、口令核验、授权兑换、登录、Shell 执行、子进程或持久化。不得将该无批准配置用于来宾验收。

## 离线复核

GCC 14.2、Clang/LLD 19.1.7、Rust 1.85.1。串行 `installed-root-programs`，VERSION=dev，REPRODUCIBLE=1，SOURCE_DATE_EPOCH=1798050328；开启 PROCESS_TASKS、SERVICE_TASKS、NATIVE_CONTEXT、NATIVE_GATE、NATIVE_SESSIONS、NATIVE_HANDLES、PTY_PAIRS、NATIVE_STREAMS、INSTALLED_AUTHORITY、EXT4_PROBE、PROTECTED_CONSOLE、INSTALLED_PS2、INSTALLED_LOGIN_FILES、TRUST_RDSEED、INSTALLED_LOGIN。PS/2 目标仅编译占位。两档仅改变 INSTALLED_COMMAND。

| 配置 | 未签封 PE 字节 | SHA-256 | 独立符号连接 |
|---|---:|---|---:|
| login | 741,888 | `7fc455ec71e520b1ae91ea962f8f7fa08c9b58df080fa0542d5cff3dd74a5abc` | 12 |
| command | 759,296 | `ff84948dc211378a6d4ed8c3d845226328cbc3ee720e6c34259d3ff7d01f4959` | 19 |

- 两档各自的 5/6 个独立 ELF 摘要均出现在阅读器、进程账本和 PE 中，不混用另一档 Shell；固定 5 种 MRDSYS 角色不变。再次启用命令档的最终 PE、6 个 ELF 摘要和 5 个 Rust 对象一致。
- 对照 C 头 96 条布局与常量断言（GCC、Clang、Clang COFF）及 Rust 提供侧 95 条、消费侧 38 条（x86-64 Linux、UEFI、none），均通过编译。访客请求类型、记录布局与槽数另按双档、三种 Rust 目标核对 6/6。无数据实例。缺前置或选项无效的 10 个构建计划均按预期拒绝，退出 2。这些不是运行时生命周期测试。

### 用户程序 SHA-256

- native-init/init：`30117a96b6f295aa85109066d0388cb46864f83534bdffec9fee9ccda06838fe`
- native-mountd/mountd：`1db04b33904f378f4241fbbd952c6a5408d136586225c0593588988f42f0c5af`
- native-deviced/deviced：`d5b1b1266d5f49cc5bd4c39ebc9cac785ebf810da659716299303cecbdf580d3`
- native-logind/logind：`72c395d3315d152ca59a31aff2a0aa8a3fc26d434f2384685343f5d53ef1c38c`
- native-mrdsh-command/mrdsh：`26f12602208084de7a02d5f9c287434b7609fb9a3c3c50d6b813b969a8bdbd65`
- native-mrdargs/mrdargs：`4b1c134fa32caf00cf6a4a9e70930ca5057f26245c5e70da4b9d29bc6a520664`
- native-mrdsh/mrdsh：`c7e1df58599f7c8972e01ae46937c4c7749d937ef453a97a0b42ea9dd874f11a`

### 原始日志 SHA-256

只保留摘要和上述结论。常规构建与切回关闭态见下节。

- command：`fd5a5af68eb29b685164d10f99a10a8142f0b020b05d7ccd41df7df3c005b514`
- command-dry：`cdc3349570ce2a988af3186b4ffe40a53862279ea3a56cdd1b4bb8519cd1986e`
- command-build：`f5d1e80a27ca080811af23679c6441f149cbb6a62ba7ef9936458a4a9d1fad35`
- login：`5b9dba62dc9034133c883ff09f9e2480d21cce317e034c55415f1bbdf4d8c64e`
- login-dry：`319a83084e83698753e3fd026aa7df734363aace9ead690944eb0967eb5beeb6`
- login-build：`53ed37451e569b5f1d9bda53f6b2e09203bca8865d172a756d5ad2e788674183`
- again：`fd5a5af68eb29b685164d10f99a10a8142f0b020b05d7ccd41df7df3c005b514`
- again-dry：`cdc3349570ce2a988af3186b4ffe40a53862279ea3a56cdd1b4bb8519cd1986e`
- again-build：`6cdc56f20d6e020877ffd41088ccdbd645e98c1fc2977ea9cb1e6bb3bf08f1dc`
- negative：`36caa26e7ff6cf9ad15ef9a796e282e92334680b37f7a3c45e3772aacb28dab4`
- layout：`dee379fee154328a0ae6672e6b714449b3f0873f7536fdce3735855167e12133`
- visitor：`33376ecb6638e05a3298c8df063121741f17577490bdf477ab30942b09d0687a`
- source：`a8fdf943cf1a0c98650efe4d434007fa5966a3c15669d78c7cf2499fd1447959`
- scope：`6a339e8f4cbfead8598dce80ebce97dd6f8f09db226ea1e96dd87f2e789ca635`
- audit：`7b427f9ae11f4cedb97585cf086ee897a12fa11a41af348dac46b13d080bcf97`

## 默认隔离与配置切回

**原样比较没有全过。** 主仓与候选各两次独立干净构建，固定工具版本 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da 的 11 件输入均按 Makefile 核对摘要。四次 `all check` 各通过 5 个宿主可执行测试和 23 个 Python 测试（含模拟检查，不是 QEMU）。无功能开关的 `installed-root-programs` 另作对照。各自源码树的 6 件普通产物、默认部署 PE 与 5 个部署 ELF 两轮摘要一致。**同树可复现，跨树整件不同。**

### 首次失败与复核

1. 首次主仓普通构建测试通过后，采集脚本把默认档不生成的可选 native-clock.elf 误列为必有产物，摘要采集退出 1。保留原记录，按实际构建计划取 MBR、stage2、early、EFI、BIOS、测试介质六项，不额外启用功能。
2. 原始全文件摘要对比，普通 EFI、BIOS、默认部署 PE、受保护固定命令档关闭登录后的 PE 均不相同，初次 cmp/diff 退出 1。未改写任何制品。逐项解析 PE32+ 的节表与调试目录，并对所有原始字节比较：三个 PE 的时间戳和调试目录时间戳均为 0；差异只在 .rdata 的 CodeView/RSDS 标识首 8 字节，.text、.data、.early、.reloc、.mrdroot（存在时）及文件其余字节完全相同。BIOS 在 0x4200 处原样嵌入各自 EFI，差异也仅在对应 8 字节。不能将任一跨树样本互换封签。
3. 首次中间对象分类只计入 COFF 时间戳与调试节本体，遗漏调试节的辅助校验字段，检查退出 1。再读 COFF 节定义和符号表，确认命令档两侧 C 对象的其余差异是 `.debug$S` 的 4 字节辅助校验字段；main.obj、modules.obj、reader.obj、scheduler.obj 的全部变化都属于时间戳、上述调试节或其辅助校验字段。实际代码和其他内容未发现差异。

| 原件与变化偏移（文件起点为 0） | 主仓 SHA-256 | 候选 SHA-256 |
|---|---|---|
| 默认 EFI，0x6d15c–0x6d163 | `28e82755c711a7dc57756662554714c2a432819a08c0ac749b25033136be485c` | `759af8f2b81905bca1a22a295772c1ee04a2552fa85bdb58e5c88910d8f2ec6f` |
| 默认 BIOS，0x7135c–0x71363 | `6ed0a838d27d088c74dc6b91feec3491d60c3fed4157c638f8d79a52401f7c11` | `bf315fdc916b53636614eaa4445950818b134d561964664feca8ba2ca262da31` |
| 默认部署，0x76bd0–0x76bd7 | `5202f059248bb7865d5dbffda9e1036b35c088154adaeb56d1b6157dc712c8c2` | `adc8024cabca7940a2a944f68e3de1225e17c3c247b593c7064d4cc44bde420f` |
| 命令档关闭登录，0x927d0–0x927d7 | `586bcd6027026d1ff378aefbfeb83061477addc8738a7c2f97dbf1eb9a420cf9` | `a95e26bd845feb10b3197e53edcca33b77b5f06d1dffda4cf4234a5336fd3c86` |

默认档的 MBR、stage2、early、测试介质跨树逐字节一致，默认部署的 5 个 ELF 摘要相同。命令档在同目录依次执行登录+命令 → 登录 → 关闭登录并保留命令 → 再开登录+命令。关闭登录时对照主仓相同档，6 个 ELF 摘要及进程、受保护终端、阅读器 Rust 实现、地址空间 4 个对象相同；重开时与首轮同档 PE、6 个 ELF 摘要和 5 个 Rust 对象一致。以上仅比较静态产物，未实际引导。

### 隔离对照原始日志 SHA-256

- initial-artifact-check：`581fd540a16e853fe816b7a74d5ef86f27748b05b341e50f79df04af5802c3e0`
- initial-artifact-sha：`57f8194031d2242164bcf60614c1efe39a1119cfe1dfa9569eeea6391f14bc64`
- reconfigure-failed：`6ef3f4bc852d495376416a6d136dd3fdc7258231b50775f1d4f25a253cbe3e15`
- all-original-differences：`eaee7a46ee2a9b09e62cf2e33408fee8dc04288ae5d6a57610d695fa72dc9ec2`
- compare-initial：`87901f46b24c836ac1c5c0cc026f10041314dfd4d6fe675bd00e6d18dbabf90b`
- compare-full：`0880e24489e9bff720ceafdd85a591bf3456fe59251758e01108731128a20013`
- 主仓 1 normal-build：`b1e40651c89a78a3a60390f87630fe9e412896cde12a27892f64b30a33ea483e`
- 主仓 1 disabled-build：`60ffe076b130d66ffb9f1b2eb944fa8d1fb0d605f9076d482a29fee0eef9572a`
- 主仓 1 normal-dry：`8dffd147f9c05e4cdcff1799a6724f38e8fc2dd9ee5ec7818c1ece530548e22b`
- 主仓 1 disabled-dry：`891e14d9b4875b3e9b106238f8e76c2d87461b15458461dfc26165de567da2a2`
- 主仓 2 normal-build：`1784df578fb8d3283db4b85901e4394ae00dd982a0a8888c51e6ed1c170a7f6c`
- 主仓 2 disabled-build：`60ffe076b130d66ffb9f1b2eb944fa8d1fb0d605f9076d482a29fee0eef9572a`
- 主仓 2 normal-dry：`19e6c97a625910ee6e45aeb631af7b876cf975c9e1f8b26177ddfb6dec01edcb`
- 主仓 2 disabled-dry：`891e14d9b4875b3e9b106238f8e76c2d87461b15458461dfc26165de567da2a2`
- 候选 1 normal-build：`80ba7ac7df74fb95cde32e5a08bd4ba3060b7a34776e47b5df0dee393c207427`
- 候选 1 disabled-build：`05775bb513ae504a4c3927d6cc797b789062a527c1a599cf9ee5fd77538982eb`
- 候选 1 normal-dry：`4caa77c59583915b71bb93f63d6d2b473eb553185a2e18bebd0ff1142f9fd457`
- 候选 1 disabled-dry：`667faa9a82dcec478c969f2c05fb4fc62b43b5a99fa249fd1aa27547a78e3288`
- 候选 2 normal-build：`a8cfaba212bbdb4e7626afc9ae4f6ff9128eccbfb8d4b3f90a43319afa5fb4d3`
- 候选 2 disabled-build：`05775bb513ae504a4c3927d6cc797b789062a527c1a599cf9ee5fd77538982eb`
- 候选 2 normal-dry：`19d37b8cd936260f47da5b3415e2d1368dcb8f1b9100e8093dbb7e721660f003`
- 候选 2 disabled-dry：`667faa9a82dcec478c969f2c05fb4fc62b43b5a99fa249fd1aa27547a78e3288`
- reference-build：`51e29b25f30987ea4769eb00ee73fab0fbfea94d173b5132a691772a40176f0b`
- reference-dry：`554d04d8254fb53e07477258d61cd43618146da4254041c079e25b61b2ff6948`
- reference-sha：`3456ca9b7dd28fcdf98d7b4fcfce9f2d655ec8892c20c62bb1f672b684b585c7`
- reverted-build：`6563b7b6aeaf75eea05976645bc306f266ab86b226517ce45e6252121741f2c1`
- reverted-dry：`3fc41366fafa19a1df328c0bd4b98fb085dd432a62c82beb0328e748cc4508b1`
- reverted-sha：`a1ba7baf5aa72bb2f77969e17b7b113bc16c80ed918d690de649b91fe38abf1f`
