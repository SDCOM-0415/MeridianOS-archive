# 固定 logind 运行请求与清理：宿主功能回归

2026-12-31，主仓 `e7cee44767f40018e858b716aaac7d7ddd34dc3c`，源码树 `7f3d0ea4aee14dc74a824b96b7c60f8be909f90d`，对照 `3141b8d6364cfb5590b65e7ebb5efcfd00bde1a8`。Linux x86-64 容器，Rust 1.85.1、GCC 14.2.0、Clang/LLD 19.1.7、Python 3.13.5。仅宿主 CPU 与目标交叉链接，未启动虚拟机或固件，无来宾画面。**不属于真实介质、根卷首读耗时、普通用户执行或登录验收。**

## 结论

- 开启专用核验档，编译后的固定入口 + 进程分派：A、B 各 12 个独立宿主进程，Clang C -O2 / Rust opt=2 和 GCC C -O1 / Rust opt=1，共 **48/48**。两档密码原语均 C -O2，固定用户入口使用同一份实际目标对象。
- 单独检查编译后入口：基本、专用两档分别用 GCC/Clang 编译宿主回调（C -O2 + UBSan），各跑 A/B 每布局 193 组，共 **1544/1544**。其中每组布局 144 个固定帧字段或卷字节变化。未提供运行接口时不发送 READY、不请求启动程序；STOP、有限期限、完整交接和重试规则沿用。UBSan 只覆盖本检查的 C 回调，不是整个内核。
- 专用档未封装 PE 879104 B，SHA-256 `fca88997b1f4e179f5265a604e64442c6ffe8c2a5e1d79c73368e71f51753b75`；固定 logind ELF 12492 B，SHA-256 `a1d72b4a2faf5f8d1b06d8f192bac72bc37c7ac3a4e77ccc3bbac9d622052aba`。记录本次构建，不作为交付预期或独立批准。
- 关闭核验线程、其余部署开关相同，基线与最终版的五个 ELF、`process.obj`、`protected-console.obj`、707072 B 的 `kernel.base` 均逐字节相同。此处未宣称所有中间产物逐字节相同。普通和 Live 启动未在本批验收。

## 路径与边界

`host.sh` 只在临时副本增加入口及测试模块，调用实际 `mrd_logind_v1` 和核内 `process_native::dispatch`，不改其判断。使用真实进程/授权表、IPC 队列、两存储角色的读取与就绪交付、组监督收件、受保护终端、保管槽、专用核验代码、记录借还、PBKDF2、独立许可检查、固定 Shell 映射、PTY、账本发布和进程回收。固定程序用 SysV 适配器代替硬件调用门。测试应用只收到阶段字节，不持有地址、账户或凭据授权。

模型边界：模拟首任务和三个服务的任务/地址空间及映射确认、内存复制边界、机器时钟、排队/换栈/任务生灭、独立账户策略、输入设备、熵源、块设备和 ext4 文件访问。预置合成卷、程序钉扎与初始进程槽，随后走真实队列；五程序正文取自本次构建。合成输入和记录由 `fixture.py` 临时产生并经管道提供，仅供功能检查，不是生产登记或信任来源。没有从固件、设备或真实文件系统读入账户。程序退出指模拟任务离开后由进程层实际退账，不表示 Shell 执行了用户指令。

| 场景 | 运行接口与实际观察 |
|---|---|
| 0 | 只登记较低层的会话来源；关联后仍无运行能力，关闭关联，退出 5；没有 READY、采集或预约。 |
| 1 | 编辑期间 STOP；清理已开始的提示，无核验任务。 |
| 2 | 核验未通过，撤销原请求、回到第二次提示，无授权。 |
| 3 | 原任务采集与提交、独立许可、真实 Shell 发布账本三次观察；模拟领袖退出、真实回收、第二次提示、STOP。 |
| 4 | 已核对但策略不予启动，不产生 Shell，清理后重新提示。 |
| 5 | 监督收件后把时钟推进至父启动期限 500 和本地启动期限 510 之后才开始采集；确认发布后跨原认证期限，三次观察有效，退出后再提示。 |
| 6 | 已发布时 STOP，首次清理为 AGAIN；领袖退出和回收后第二次确认。 |
| 7 | 预约后、捕获前 STOP，首次清理为 AGAIN；专用任务实际退出路径与回收轮询后第二次确认。 |
| 8–10 | 依次为名称不匹配、原编辑计时到期、预约期限到期；每次独立撤销，再提示；未发放会话。 |
| 11 | 独立保管方前三轮限速，无提示、无预约。允许采集后编辑并停止。 |

场景 1–11 都在登录就绪入队后、整组就绪入队后各尝试一次 READ。两次均为 AGAIN、提示数为零；仅在监督器实际收件后允许采集。停止使用正式控制方向。每个场景都核对未遗留设备模式或模块借用；有运行接口的场景还核对无会话、PTY 或未收核验任务。提示计数来自测试设备收到真实终端模式切换，不是截图或显示内容验收。

关键输出（A，Clang）：

```text
case=0 supervisor=false before-receipt=0 prompt=0 step=0 reserve/withdraw/check/record=(0, 0, 0, 1) ledger-check=0 quit=0 tick=10 exit=5 drained
case=3 supervisor=true before-receipt=2 prompt=2 step=49 reserve/withdraw/check/record=(1, 1, 1, 4) ledger-check=3 quit=1 tick=60 exit=0 drained
case=5 supervisor=true before-receipt=2 prompt=2 step=49 reserve/withdraw/check/record=(1, 1, 1, 4) ledger-check=3 quit=1 tick=3756 exit=0 drained
case=6 supervisor=true before-receipt=2 prompt=1 step=45 reserve/withdraw/check/record=(1, 1, 1, 4) ledger-check=1 quit=2 tick=56 exit=0 drained
case=7 supervisor=true before-receipt=2 prompt=1 step=43 reserve/withdraw/check/record=(1, 1, 0, 1) ledger-check=0 quit=2 tick=54 exit=0 drained
layout=1 service driver 12 independent processes PASS
```

## 复跑

在隔离的主仓源目录操作，`EVIDENCE` 为本记录所在目录的绝对路径。配置好项目所需目标的 Rust、LLVM 与常规宿主工具；如目标编译器是包装器，通过 `TARGET_RUSTC` 指定，宿主脚本直接使用 PATH 中的 `rustc`。建议两种构建档分别用干净工作目录；不制备或运行介质。

```bash
# 在各源码目录下分别执行，worker=0 和 worker=1 各一次。
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 \
  NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 INSTALLED_AUTHORITY=1 \
  INSTALLED_LOGIN_FILES=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_TRUST_RDSEED=1 \
  INSTALLED_LOGIN_WORKER="$worker" RUSTC="${TARGET_RUSTC:-rustc}" installed-login-owner installed-root-base
bash "$EVIDENCE/check.sh"
if [ "$worker" = 1 ]; then
    CC=clang OPT=2 bash "$EVIDENCE/host.sh"
    CC=gcc OPT=1 bash "$EVIDENCE/host.sh"
fi
```

## 调整及完整日志摘要

- `owner1` 失败：E0603，跨模块直接调用私有轮询；`owner2` 早期试编通过。终版不接管轮询，只确认专用线程的实际回收状态。
- `cross1` 失败：E0308，身份值类型不同，改为显式逐字段转换。`cross2` 链接失败：裸目标没有长度不匹配的 panic 支持，改为已检查长度上的有界拷贝。`cross3–6` 分步链接通过；`cross7` 为终版专用档。
- `host1` 失败：宿主适配器混用两种 Answer；`host2` 缺未用到的调度器出口和统计符号，补入不可到达断言；`host3` 在 A 的场景 3 中断：模拟页框分配器误要求单层保护，修为确认永久控制台和已有保护，凭据仍严格要求单层。`host4` 先复测场景 3，`host5` 两布局各 8 项，`host6/7` 两布局各 12 项，均通过。随后 `clangfinal/gccfinal` 复测补强的 IPC 与 PTY 观察。
- `previous` 是关闭档对照；`basic1/2` 编译与功能通过，但入口函数提取使基本 ELF 增加 16 B。`offtest1` 强制内联仍有差异，未采纳；`offtest2/ontest2` 用条件编译块保留原基本入口，恢复基本档字节且不改变专用 ELF。`basic3` 最终关闭档通过；`profile-comparison` 为长度和差异计数。`entry1–4` 和 `entry-basic*` 都通过；最终采用 `entry4`、`entry-basic3` 与 `service-clang/service-gcc`，不重复计算历史轮次。
- 宿主测试无图形界面；没有提交完整日志、构建物、凭据或归档包。以下为各原始日志 SHA-256：

```text
4969c8121fbc4cfeea2444278afbde2e07976fd9f4f4fe9e8d9ecb7a5166c761  basic1.log
73056858826d893497f68cb3d9b8dae0a66707b60ae3d6d7186cc679fafe8a21  basic2.log
8708dd8cff9865a2fddfb32ffc409fce1183c9bc66905d46dd8bfd800d0dea89  basic3.log
bddb0034caecacf4e9e09eced8f16036ef9c85633ea55fbde885e736f23fc76b  clangfinal.log
632ce5544a282ebad0f5445ed8b4aa1f287a8438abd382c3b90a3d7602fd6e61  cross1.log
6d817e20559f97df4393e7be08b5514a444feebe3e50848f3d9511534bb2c267  cross2.log
11a1417824342c0d5d57b7bd352ec55592d2baf20de2f27dd056010b1ad18de1  cross3.log
74e7a6484445c6b257a91eb91b182efe01e9dccaa8bd658e6b42d361a48c19fb  cross4.log
ad1701b5c9991cae1ee950c44db2bfb1880d297760aee50068a74ee86de9d6e8  cross5.log
e756e29785c2305b9a86bd867ad90ac4cb7b017d01ec1f5472b14ab3d74400fb  cross6.log
ec5d3c6cd72c043c3c2ce7483235cb4b75a7303ebdff7b7a02b0e9e27b531aaf  cross7.log
6d3d131ce56213db26f0ef75a856068cd8bf53aa3c57bd71058afca815502d23  entry-basic.log
6d3d131ce56213db26f0ef75a856068cd8bf53aa3c57bd71058afca815502d23  entry-basic2.log
6d3d131ce56213db26f0ef75a856068cd8bf53aa3c57bd71058afca815502d23  entry-basic3.log
1e685ac4fd2eb217811b1c640a9b25858b97c8b930fb9de85209896ca8056e41  entry1.log
1e685ac4fd2eb217811b1c640a9b25858b97c8b930fb9de85209896ca8056e41  entry2.log
1e685ac4fd2eb217811b1c640a9b25858b97c8b930fb9de85209896ca8056e41  entry3.log
1e685ac4fd2eb217811b1c640a9b25858b97c8b930fb9de85209896ca8056e41  entry4.log
d700cbffb24f6add4b3ba5d926fde6266456b12a275abf98aba87d3ad03debb7  gccfinal.log
c000c7fbc249eee391350951436204ce2cbd88fff056481977009115fc7ac63b  host1.log
ff50f186b85c24ba485294bb1c54db93809f1cba5c1b0d827fff85bbf9b1626d  host2.log
914cbbe1a52781b7966507fa79767f57699ea3654b9bf9e448147add2fb26c04  host3.log
b3e262b3a816efb080f6a762f766c2eddf62dfffe482efdf2588059ea479cb65  host4.log
cd05dccb385633d3e72647c02896f25d437f65275f34fbb3c35c751378149fbe  host5.log
bddb0034caecacf4e9e09eced8f16036ef9c85633ea55fbde885e736f23fc76b  host6.log
d700cbffb24f6add4b3ba5d926fde6266456b12a275abf98aba87d3ad03debb7  host7.log
f8ec3598f7eea00819e838b93d3964759d76e66558602fab55e100761192e6dd  offtest1.log
c6719514585222014008b046450a02a1a61a1a066f3f9b548b6ac65bbef011c2  offtest2.log
90fcff1b3e7abf9011999ff04e126223b78ca00bd6a496c49edb7b2d17ad9f5d  ontest2.log
8861a54b78a153b0daf339912168b7f18f25cb84a6123cd03ed106e80c1a05bc  owner1.log
d819ff0bed6874c6f369569d1c30cb8d3da34fed3336e134a366045079741a66  owner2.log
28470386fbd96533f4839ad1b96539de9c0f05522b5c9af91dac23aca235f1f9  previous.log
dcc1eb44c0098b3ca6b21b34b46ff5194e2243508e1efef9df72508b1d317980  profile-comparison.log
bddb0034caecacf4e9e09eced8f16036ef9c85633ea55fbde885e736f23fc76b  service-clang.log
d700cbffb24f6add4b3ba5d926fde6266456b12a275abf98aba87d3ad03debb7  service-gcc.log
```

## 根代理独立复核

- 按最终 tree 重新应用补丁（SHA-256 `8211fc11a3d48934226443d5c7b130632af23356c982c8e158a40a36c9eb2831`）并在独立空目录干净交叉链接。根复跑未封装 PE 879104 B，SHA-256 `ef5aa10142a89f38568579862818ec8f89a6f917b78763ec79226e104157168e`。五个 ELF 与作者构建同字节。完整日志 SHA-256 `5f11831b74204bef7f637e6564ce86e3d000a19b85b1668805ebede1e16ba004`。不将另一次 PE 的校验值当作本次同版部署批准。
- 独立 `bash check.sh` 专用档 772/772，完整日志 SHA-256 `1e685ac4fd2eb217811b1c640a9b25858b97c8b930fb9de85209896ca8056e41`；独立 `CC=clang OPT=2 bash host.sh` A/B 各 12/12，完整日志 SHA-256 `bddb0034caecacf4e9e09eced8f16036ef9c85633ea55fbde885e736f23fc76b`。均与作者日志同字节，不重复加到总数。
- 复核重点为固定任务的真实调用门、完整后端与监督实际收件的分离、原认证期限不延续到正常会话、实际发布账本、关闭待回收，以及未登记时仍拒绝。只核合成部署宿主模型，未注册实际部署持有方，未启动来宾。
