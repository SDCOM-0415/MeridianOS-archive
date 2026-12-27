# 登录代理私有候选：停止时的编辑器清理与客户端通道拒绝

2026-12-27，Linux x86-64 云端宿主，Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2。正式基线 `f28e665e26c7f89f30cbce1398c5ca2494ab5437`；本记录为未合入的隔离组合，不改变路线图或验收状态。**仅交叉编译、静态检查、宿主白盒与传输模型。无来宾、无固件引导、无截图、无加速器。** 未配置独立批准，不提供有效身份、密码、账户记录、签发或会话；未执行 KDF、目标 ELF 或 QEMU，未制作新封签。

## 可复核输入

遗失的旧 22 路径树 `a732beafe7758fd26b53dce6943ce86db60927e6` 没有恢复。可追溯的原 24 路径差异 SHA-256 `b42822b60d12716f804dfe908bdfa80ebef6381255c833517c891522c33aebae`，按正式基线已新增的 pair-review 条件调整一处补丁上下文后重放。此次未修改密码算法、轮数、存储或设备策略；原候选的密码库仅保留按目标链接 COFF 对象而非裸机 ELF 静态库的配置差异。

1. `recovered.patch` → `5f04ad80dbd1df65156331583eb19c11e595acbb`。恢复的私有代理、默认关闭的 MLBC 客户端和构建接线。未声称与遗失树一致。
2. `console-only.patch` 只改受保护终端、私有声明和说明。独自应用到基线的树 `eadd066dba6dbcc329cb820a82e105ff244c6cfe` 无消费方，不构成实际停止修复。
3. `broker-only.patch` 依赖前两项。`2759ee8152dad46fc56acc78f4beb3a32d68feaa`（`complete.patch`）是未加客户端通道修复的中间树。
4. `client-only.patch` 只需第 1 项的部署客户端。四项顺序重放得到 `ab62c828617180ca2aa290c0c0d371baa7bea7de`（`safe.patch`，27 个路径）。新独立索引 `git read-tree HEAD`、逐项 `git apply --cached`、`git diff --cached --check`、`git write-tree` 通过；合并差异与 `git diff --binary --full-index` 一致。没有核验线程后续改动。

差异 SHA-256：

```text
a79928ef481b45788b69736bfa5a457f4492cc9f9762946eb4acb207520f21a3  recovered.patch
2e7e721bb166a55546eb5fc91244432da4dbe9115d3193a9e62c8152fda8f0c7  console-only.patch
cca646b0a924dd9f44187d49485bd3c8ba485a8a8b4d4399e3241108f94aecd6  broker-only.patch
99004288d25cb61f1156a034fa72eb2572e65f8f7add4d3228e6fa47fe37bb2b  complete.patch
0d5f31a58a1aeed41bbdcab1785a82f56f9cb520164db6ee4a82744225db664d  client-only.patch
20c299d949719edb2d06e8dc05608b357137735e5c47a777f60b77b22c6d6136  safe.patch
```

## 失效路径与边界

- 旧候选在开始输入但还没有请求号时，只取消已编号转移，未必当场擦除名称、秘密或待提交编辑器。现在先关闭采集和兑换，释放代理借用后按原请求号取消，再由永久控制台或绑定的 logind 用完整原租约复核。真正有效的较新尝试不撤销，零号从不作为通配符。设备、挂载、时钟或隔离失效不确认清理，并停用原绑定；不把暂存撤销当成验证线程已回收。
- 第一轮组合模型误以为已有请求取消后发生挂载或时钟失效只会进入一次隔离，计数实际为 2。复核后保留产品逻辑：先按号撤销，再在检测到失效时进入 Lost；修正测试期望和设备断链替身，重复清理不再产生状态变化。没有降低清零、重复授予或旧请求保护断言。
- 旧部署客户端收到标准输出与错误流重合的畸形启动记录时，曾在 OPEN 前尝试往控制对象写 24 字节固定诊断。首轮严格模型拒绝并报告断言；增加记录后 GCC、Clang 各自复现。部署档现于诊断前直接返回通道错误 4。默认档允许 stdout/stderr 共用的既有规则不变，默认 logind 与独立基线构建逐字节相同。新部署版 logind 摘要已变，不能复用先前封签。

## 命令、测试与结果

同一隔离目录串行 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328`，Rust 目标使用匹配 sysroot。部署程序：

```sh
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 SERVICE_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_SESSIONS=1 \
  NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 INSTALLED_AUTHORITY=1 \
  PROTECTED_CONSOLE=1 INSTALLED_LOGIN_FILES=1 INSTALLED_PS2=1 TRUST_RDSEED=1 \
  INSTALLED_LOGIN=1 INSTALLED_LOGIN_PIN=0 INSTALLED_COMMAND="$cmd" installed-root-programs
```

- `cmd=1,0,1`，PS/2 目标仅编译占位；未启用命令 IPC、跟踪或 HOME 写入。独立终端档省略登录及 PS/2 开关。无批准时 `nm -u` 的代理对象有 `os_console_recheck_idle_v1`，无受保护记录读取引用；`objdump -d` 的预检正常出口唯一且为 false。另以 `make … INSTALLED_LOGIN=0 native-logind` 对照。
- 宿主 `bash h/console-test`、`bash h/broker-test`：Rust `--test -Dwarnings -Copt-level=2` 及 `z`，启用溢出与调试断言，单测试线程。**仅在独立副本末尾追加白盒测试模块**，使用不可用身份、非 ASCII 内存标记、替身时钟、连接、线程和设备状态。无有效服务或会话、无 deposit。这不是生产授权端到端测试。
- 每档 354 个终端状态用例、11 个新编辑器边界用例及 252 个代理组合用例，共 617。新一轮只改变编辑器采集指示：空白开始、旧号拒绝、新号等待、重复开始无效。组合直接调用关闭及监督决策，覆盖 84 个直接关闭、84 个监督撤回、84 个已停用场景；其中 90 个未编号、162 个已编号。165 个隔离未确认均拒绝，关闭后重新开放和授权均为 0。未模拟成功登录或活跃核验线程。
- 宿主 `bash h/client-test`：`ld.lld -m elf_x86_64 -r -static -T sdk/targets/x86_64/component.ld --gc-sections --undefined=mrd_logind_v1` 链接真实部署客户端对象，不执行 ELF；复用 SDK、原生 ABI 编解码器，寄存器传输由内存模型提供。GCC O2 + UBSan 仅 C 边界，Clang Oz 各 77/77；8 个错误流重合输入均静默拒绝。4,617 对正常 MLBC 控制帧只证明客户端协议次序，不是兑换成功。

```text
fresh_editor=11 old_request_rejected=11 next_request_waiting=11 blank=11 duplicate_begin_ignored=11 grants=0 deposit=0
integrated=252 direct_close=84 supervision=84 retired=84 no_request=90 numbered=162 isolation_unconfirmed=165 grants=0 resume_after_close=0
wire-only shared_channels_silent=8 cases=77 stopped=8 completed_pairs=4617 redeem_frames=4633 diagnostics=59 calls=19139 READ=0 SPAWN=0 grants=0
```

## 产物复核

中间树和最终树分别独立执行 command → login → command，回切后命令档未签封 PE、6 个 ELF 和终端、代理两个对象逐字节一致。

| 配置 | 未签封 PE 字节 | SHA-256 |
|---|---:|---|
| 仅终端 | 662,528 | `7121698ba65d995178676bb5e498ee698e9a12d1b0f2bdb86c063165cd637d5c` |
| 中间 command | 759,296 | `69638c7ef5e2a78117f8b4072d59b8e9bd0c6c85612d26a10c4d87b1b77a0c13` |
| 中间 login | 742,400 | `5300b3f404039c1ff92f08170e7e5376fbf01ac0820888052e1723a6dab1494e` |
| 最终 command | 759,296 | `b7c8277af58b1d52ddf6aad69fe465c40167054422dfd5d2510a4fba0b72c140` |
| 最终 login | 742,400 | `a0b49f8089462d92d4149a99131186e1b50d02a4dc6c2a29a420931e5da288b3` |

程序 SHA-256（最后一项为非命令 Shell 档）：

```text
30117a96b6f295aa85109066d0388cb46864f83534bdffec9fee9ccda06838fe  build/native-init/init
d5b1b1266d5f49cc5bd4c39ebc9cac785ebf810da659716299303cecbdf580d3  build/native-deviced/deviced
1db04b33904f378f4241fbbd952c6a5408d136586225c0593588988f42f0c5af  build/native-mountd/mountd
f4fa3d4d58206b3f4ebe209c5d3426437b113b04f2e72adc9919359eab00dc3d  build/native-logind/logind
26f12602208084de7a02d5f9c287434b7609fb9a3c3c50d6b813b969a8bdbd65  build/native-mrdsh-command/mrdsh
4b1c134fa32caf00cf6a4a9e70930ca5057f26245c5e70da4b9d29bc6a520664  build/native-mrdargs/mrdargs
c7e1df58599f7c8972e01ae46937c4c7749d937ef453a97a0b42ea9dd874f11a  build/native-mrdsh/mrdsh
```

默认 logind：`3a462155868b84dfff0376db7fc9d62eb092ab8dcc9646b9643ffad869b5134f`；修复前部署 logind：`72c395d3315d152ca59a31aff2a0aa8a3fc26d434f2384685343f5d53ef1c38c`。

## 全量原始日志 SHA-256

保留通过与失败结论、关键摘录和摘要；不附全日志、二进制、输入或测试包。

```text
371cd0417a1b6234651952be94ee5e1d819012637270128f00f8ead7a2bfa013  build-matrix
d7ec301850a4189136001c3152db454b006cdd02c0198b343a360af740f137bd  client
150984efae25bf73af455364aa1f034f140992bec1db5334e55e348a8c1a725f  client-build
ddc83ac9a76617cb38233a0bd30b10a661df273313020056064b88d386ff3fd4  client-check
aa767c392f81ddbe8b5d631f784a449e14b592aff8415cc0baf3f0b25dc8b725  client-fixed
5d431e1ef6db44116c385d22bdc381d0d7c4091a4a81a1973739b90e1cf2bd62  close-build
5d431e1ef6db44116c385d22bdc381d0d7c4091a4a81a1973739b90e1cf2bd62  combined-command
7905a54639985992052a921b6b895d6c10fe4002b8e50ac96a68e3d8c194db0a  combined-login
5d431e1ef6db44116c385d22bdc381d0d7c4091a4a81a1973739b90e1cf2bd62  combined-repeat
90e0055e6980c9f6355678fb632423c7e0a79065cec8f9059d02ce4339f8fa0c  combo
eb3ec1eebc16e96c9e6042c95ecc183b6671e208b3a82c6dce3f12da1382edcd  combo-final
a3ecdc522d456570c9098ec36ec82afb8df87d7450dbe0a707844577cdd41f8d  console
5ab90a918074b8db42fe488208eab78f8ee134c1e679ca00e5d6a76300bcd7a8  console-fresh
81b482752e66215bd885bbef58db08bd88bf650be2536477045a55d06868e079  hashes-command
a2a505ac76896212e33e4bde66fdfe5107a12d57e132bc4ca208d2941e30a5a1  hashes-login
81b482752e66215bd885bbef58db08bd88bf650be2536477045a55d06868e079  hashes-repeat
4f9abd9d530d1679709a4d333be811adc94c184ada94a8c5ecb89d637294cfcf  prepare-command
4f9abd9d530d1679709a4d333be811adc94c184ada94a8c5ecb89d637294cfcf  prepare-login
4f9abd9d530d1679709a4d333be811adc94c184ada94a8c5ecb89d637294cfcf  prepare-repeat
f0f44278b260e8bc83f7e4fec37add0037339646445ea4382676954128b2075c  recover
215d33f6b0df0cd035bd96d17b9d34a6875c69d541635ea7fe6957e24bfde0d9  recover-build
aa767c392f81ddbe8b5d631f784a449e14b592aff8415cc0baf3f0b25dc8b725  safe-client-fixed
5d431e1ef6db44116c385d22bdc381d0d7c4091a4a81a1973739b90e1cf2bd62  safe-combined-command
a661f80ea09a7d8735f2cb5b4816c8035d05d9d596d34d7b0aa469f2a6037313  safe-combined-login
5d431e1ef6db44116c385d22bdc381d0d7c4091a4a81a1973739b90e1cf2bd62  safe-combined-repeat
145c7974027d51758fe083cd0912ef244e8058d81947f31636ed7f7bd48c995f  safe-combo-final
1143e874505d7c14c4751750993ad55c9057021197c2988110e5baac9a9a7be4  safe-default-client
f166495b9e02c44c39ca13f3f4b489cc514bcc8d0a11009511537390b0b51ca7  safe-hashes-command
c4276202a6511a4db1ec04ef3f477e5f070e26fa5d184586a43e730c64e9c850  safe-hashes-login
f166495b9e02c44c39ca13f3f4b489cc514bcc8d0a11009511537390b0b51ca7  safe-hashes-repeat
9bb16d45d100f2a72685bf28c8d954571adde4537ae6d33a6126c016f73b6e2b  safe-matrix
4f9abd9d530d1679709a4d333be811adc94c184ada94a8c5ecb89d637294cfcf  safe-prepare-command
4f9abd9d530d1679709a4d333be811adc94c184ada94a8c5ecb89d637294cfcf  safe-prepare-login
4f9abd9d530d1679709a4d333be811adc94c184ada94a8c5ecb89d637294cfcf  safe-prepare-repeat
b72182d8df2baf8620152c8524e9de0dd5c1df07b290ba119ab53f70980d0aaf  safe-symbols-command
b72182d8df2baf8620152c8524e9de0dd5c1df07b290ba119ab53f70980d0aaf  safe-symbols-login
b72182d8df2baf8620152c8524e9de0dd5c1df07b290ba119ab53f70980d0aaf  safe-symbols-repeat
4d0d75eaec8f67d76fca98a07067d3ee9520ba1104df4fc820124ecb092845d7  standalone-build
b72182d8df2baf8620152c8524e9de0dd5c1df07b290ba119ab53f70980d0aaf  symbols-command
b72182d8df2baf8620152c8524e9de0dd5c1df07b290ba119ab53f70980d0aaf  symbols-login
b72182d8df2baf8620152c8524e9de0dd5c1df07b290ba119ab53f70980d0aaf  symbols-repeat
```

**未覆盖**：受信安装审批、实际记录读取和核验、真实服务与内核交接、普通用户登录、Shell/固定子程序执行、会话注销、数据落盘及重启、Legacy/UEFI 验收。当前未批准配置在 init 启动前拒绝，不能直接用作来宾成功测试。
