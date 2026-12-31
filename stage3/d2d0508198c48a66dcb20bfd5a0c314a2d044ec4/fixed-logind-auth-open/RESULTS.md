# 固定 logind：就绪前终端关联（AUTH-OPEN v1）

- 2026-12-31 UTC。主仓 `d2d0508198c48a66dcb20bfd5a0c314a2d044ec4`，树 `c548b7f78a5b291a55b1e84241bdafe392b91c64`，基线 `2cb28d22c96abac12218d9f17a618f187ceddfba`。
- 环境：隔离 Linux x86-64 容器，Rust 1.85.1，GCC 14.2.0，Clang/LLD 19.1.7。宿主运行和未封存目标链接，无虚拟机、图形输出或截图。
- **范围：只验证关联的请求、答复和拒绝，不是可用的登录服务。** 对 5 个正常场景每次只确认一个同代关联；实际程序仍因没有完整 `BrokerV1` 返回 5，零 READY、零输入、零核验、零会话。未登记生产后端，未在来宾运行，不证明真实磁盘首次 READ、双固件服务启动、登录提示或 3A 验收。不含镜像或发布物。

## 复现

在对应主仓根目录，使用仓库所需的 Rust core（x86_64-unknown-none 和 x86_64-unknown-uefi）、C/Rust 工具链和 Python 3。T 指本目录；T0 指基线提交的固定 logind 184 B 只读交接记录（其 host.sh SHA-256 为 `8727e5b742e7112afd5f654b1368b06548af9219b41d9f7faa59580c53a3578b`）。宿主只链接裸机对象，**不在宿主执行裸机 ELF**。

```sh
build_profile() {
  make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
    PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 \
    NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 INSTALLED_AUTHORITY=1 \
    INSTALLED_LOGIN_FILES=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_TRUST_RDSEED=1 \
    INSTALLED_LOGIN_WORKER="$1" installed-login-owner installed-root-base
}
# 基线另跑 build_profile 0。候选同一构建目录依次切档：
build_profile 1
bash "$T/check.sh"
CC=clang OPT=2 bash "$T/host.sh"
CC=gcc OPT=1 bash "$T/host.sh"
build_profile 0
bash "$T/check.sh"
CC=clang OPT=2 bash "$T0/host.sh"
build_profile 1
bash "$T/check.sh"
```

GCC 联测使用同一冻结树与已构建的档 1 对象副本，旧档联测使用该树与档 0 的程序和目标对象副本。测试脚本只在临时树加入宿主夹具，不修改被测生产函数。

## 宿主结果

1. `check.sh`：精确的 `native.o`、同版 SDK 及静态库，GCC 和 Clang 分别构建 UBSan 入口夹具，A/B 各 193 例（含 144 个单比特变异）。1 → 0 → 1 每次 **772/772**。仅档 1、有效帧及复核通过时，在原输出句柄收到一次固定 8 B、原绝对期限的 WRITE；普通档无此请求。STOP、错误流和重复 AGAIN 的原有断言保留。
2. `host.sh`：Clang/Rust O2、GCC/Rust O1，根内 HOME 与独立 HOME 每档各 66 个独立进程，合计 **264/264**。同一裸入口通过宿主 SysV 适配器转到生产 D-028 解码、实际子服务分派、私有 IPC、C/Rust 交接与内核排队、真实保护终端代码、常驻凭据保管与 SessionV1 登记。保留原 `ready_login`，不伪造监督收件。包装器只观察、注入指定故障并转调原实现，断言永久控制台在零进程保护下进入 probe，原工作任务只在一层保护下接收 ACK。
3. 任务/调度、用户映射、设备、计时、独立部署策略、磁盘清单和 ext4 回调为宿主模型。保管方预检使用管道内一次性合成的 400 B 记录替代实际卷读取；不保存口令、记录或其原始内容。两存储角色由夹具发起真实读、READY 发送和父方接收，非两份 ELF 的实际运行。退出后由夹具调用实际 detach，检查绑定失效，不代表已验证硬件 EXIT 与调度器回收。
4. 每组 5 个关联成功场景：正常、早于父等待先获 AGAIN、父截止前最后一拍、关联号避开凭据租约、握手前裸 SEND 被拒后正常关联。初始 tick 10，100 Hz，原本地截止 510，内核实际截止 500。确认的关联必须与原帧和真实流对象相符，不能是终端或凭据租约；重放、握手前后裸发 READY 都被拒。父方就绪掩码始终为 3 而非 7。其余 61 个场景均无成功关联，覆盖缺真实保管方、错误方向/内容/期限、原 READ 复制后取消、WRITE 取消或短回执、父票变更、终端或账户授权失效、卷/流/身份不符、核对中超期、收到 STOP。
5. 旧档 `T0/host.sh`：Clang/Rust O2，A/B 各 28 个独立进程，**56/56**；无登录 READY。没有用新握手代替旧档行为。

关键日志：`open` 是固定程序发起请求次数，`probe`、`received` 是进入保管方两个入口的次数，只有 `ack` 表示成功，不表示登录。

```text
case=0 open=1 ack=1 probe=1 received=1 exit=5 read=1 recv=2 samples=1 copied=1 native-ready=0
case=75 open=1 ack=0 probe=1 received=0 exit=5 read=1 recv=2 samples=1 copied=1 native-ready=0
case=78 open=0 ack=0 probe=0 received=0 exit=10 read=1 recv=1 samples=1 copied=1 native-ready=0
case=79 open=1 ack=0 probe=1 received=0 exit=10 read=1 recv=2 samples=1 copied=1 native-ready=0
case=96 open=1 ack=0 probe=1 received=1 exit=5 read=1 recv=2 samples=1 copied=1 native-ready=0
layout=1 AUTH-OPEN 66 independent processes PASS
layout=2 AUTH-OPEN 66 independent processes PASS
```

## 构建与切档

| 配置 | 产物 | 字节 | SHA-256 |
| --- | --- | ---: | --- |
| 1，首次及回切 | logind | 17138 | `e3e9947f0dc8abbfd45650e026bd954136120fa309ddacb48fdd34d8a79ad25a` |
| 1，首次及回切 | kernel.base | 846336 | `450644ce5ec6ffb61814afbb2b08d244d8051a6ed565e20aff927286ec64e93d` |
| 0 | logind | 16834 | `43f2b2dfa8072c044ce8da630e7a5d452f4e1db5bbc859b81a1178bf418cf8b3` |
| 0 | kernel.base | 707072 | `37473dc2ea37ac4201c463fa473ff93bc712ca66cee9387ce03bce876e3c9a5b` |

- 同一目录回切后，档 1 的 `native.o`、logind、`process.obj`、`kernel.base` 逐字节相同。每份 PE 均检出本档登录程序摘要 4 次，另一档摘要 0 次。固定指令字节只存在档 1 的 logind。其余 4 份程序摘要不变。
- 档 0 与基线：`native.o` 和 logind 相同，**process.obj 和 PE 并非字节相同**。逐节比较 COFF 原始区，两个共用函数代码生成大小有差异：`starting_login` 470 → 458 B、`Assignment::waiting` 953 → 982 B。PE 总大小相同，基线 SHA-256 `7834b6f332a291692c9101209a9e305b856da5bcbd55e95f79a081065abcdf47`。独立临时副本曾试调整内联方式，仍不能逐字节复现基线 process.obj；未采用该副本。旧档以实际入口与交接回归为准。

## 失败与重测

- e01：夹具将末尾 NUL 写成反斜线和零，`memcmp(...,8)` 断言失败。初次文件只记录标准输出，断言来自标准错误。更正为 C 字符串隐含末零后 e02、两次档 1 和档 0 均通过。
- h01：宿主复制夹具引用可变静态数组，`-D static-mut-refs` 拒绝，改用值副本。h02：宿主库和裸机库的 `Name::as_bytes` 符号重复，另缺两个 Shell 调度符号；分离宿主 crate 元数据，为不应执行的两项加必失败断言。h03 A 布局 7 例、h04 A 布局 66 例均通过，最后再跑两档双布局 264 例。没有放宽产品授权或时限。
- first、second 为中间候选未封存交叉链接通过；最终依据为 gate-h1、gate-l1 和 gate-h2。byte0 是上述未采用的内联对比，不计入通过范围。旧档二进制差异未忽略。

完整日志只存 SHA-256（e01 为保存到文件的标准输出）。不附原始日志、构建产物、压缩包或中间文件。

```text
cdb87e5e11369df5d66d468e49450de6d28c3d3b36aba5c2089ae7d01ac90747  byte0.log
15cd7016cfb207630ac9dd0e173491a33102ad335c24fbc2724727db476b67ff  dual-clang.log
199c78973648ebd4cb00a46d6e79ce628310bc7f944864823050514bfa531e56  dual-gcc.log
b0cc8f9ce22e43696c9e0e3e0df583ded0dc6bf19f50da1eb0a8bfb34fe6ec4b  e01.log
1e685ac4fd2eb217811b1c640a9b25858b97c8b930fb9de85209896ca8056e41  e02.log
1e685ac4fd2eb217811b1c640a9b25858b97c8b930fb9de85209896ca8056e41  entry-h1.log
1e685ac4fd2eb217811b1c640a9b25858b97c8b930fb9de85209896ca8056e41  entry-h2.log
6d3d131ce56213db26f0ef75a856068cd8bf53aa3c57bd71058afca815502d23  entry-l1.log
e8aa1fb1fa3595665d14ae625e7077116e777ca44717d88b1db8b1c631f5a05d  first.log
9b2b224a93fbb1ed78bf060abd71ffd8a9f75e4df933652460a76a588906bc35  frozen-basic.log
4fc2c28701f987fd8d07ed02c5a494af92c7cbcf11a047d8fd1013ccc1fa4049  gate-h1.log
5f5d5564f1ff5b11f167f9ad9abce55d4122fc8a723d55c531938f39cdcba73a  gate-h2.log
52f9eae0f018132ab968495d201ae4ee3c0f22e518bde1b593833aaabbd0e7d6  gate-l1.log
7e7834850bebba9e3c7e02dee2bb55bee3bccee1baf85d20967453286ef67b6c  h01.log
2fee9fbcd49ff188f9c56ada27e18ec1c48ad0ea91c59bb321deffeb521c9d6a  h02.log
8e60c782623d83da478c32c353a1c63b8b2c5296671e33e44f75a371804ec82f  h03.log
840853342b3f521d5e8096c59eba7c999ebc7042ccde516b039f9b62f98a6a69  h04.log
37b2c512181b4fee19a0d08970c17cb9891cde48948d07564fb436dc25325a97  old-compare.log
a46145252e567a037c456373641d87432c6b7a4c58627354841f01fdab82c1a9  second.log
a8f7e8a0968e4912750262b2e87d30cb3b441f7fbcbc9dc28976a2ae39b1e6e9  untouched.log
502694b0cfe3c8c2a66f02b65cd8dae8ebd85c302f38577205d8cd4e1e8405fd  verify.log
ab79d6227dc26056451e163e312f6e7ea6d1c58308074426c392e0435463865e  worker-compare.log
```

## 根代理独立复核与复跑

- 6.3 Astra Persistent 实现和独立复核。独立重放补丁，tree 与上文一致，补丁 SHA-256 `7bc022241d26cf7ac1fcba00c50cffb8a8209c253f7032910c37c53c7bb5ad96`。核对原读取复制与接收分离、保护内只复制固定指令、永久控制台无进程保护才调用实际保管方、原工作任务一次性接收且登记，核对关闭与正常档分支。启动期限仅约束此处开通，不拿来取消已完成的后续会话；本批不放行 READY。未发现冻结树有阻断项。
- 独立空目录开档重编，未封存 PE 846336 B，固定 logind 17138 B，SHA-256 `e3e9947f0dc8abbfd45650e026bd954136120fa309ddacb48fdd34d8a79ad25a`，另四 ELF 与之前记录一致。完整构建日志 SHA-256 `4a1e17bcc39efdb778afe847c501060302db2748ff4a6c9980feeaa096f14ad5`。
- 独立 `CC=clang OPT=2 CASES='0 1 12 78 100 108' bash "$T/host.sh"`，A/B 各 6/6；正常和等一拍各取得一次关联，其余均未取得，全部零 READY。不重复计入 264 项。完整日志 SHA-256 `01ac8c0bd650b7e0c846ec823d4b84d69dce342004488b4aee14f950afc8556a`。
