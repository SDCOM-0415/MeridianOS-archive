# 普通会话固定前台子进程：独立 IPC 策略登记（仅宿主）

对应主仓提交：`d87c5ebfb72cd9710aa0cd9f7684959d9dc00e3f`。

2026-12-27 +08:00。主仓基线 f81c094ccc9f0e014e2ce524c289fb764fab7acf，候选树 9fa32a4e275f688b6b96031f809384a431868e79；本批只验证该树，不把后续集成或来宾启动算入结果。Linux 6.18.64 x86-64 隔离容器，GCC 14.2.0、Clang / LLD 19.1.7、Rust 1.85.1、GNU Make 4.4.1、Python 3.13.5，工具缓存按主仓 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da 校验。未运行虚拟机，无加速器、无截图。未读取或生成真实授权、密钥或登录凭据。

## 范围与结论

- 可选收件箱登记是在 D-029 / MRDSYS 检查后、根发布和首 PID 前执行，默认关闭。无子项委派或不匹配时不附加收件箱。没有将登录、HOME、服务或设备授权并入本策略。本次不证明实际站点批准、真实登录、硬件抢占、根挂载、用户 ELF 执行或持久写入。
- 全新基线与候选各跑 make check：5 个宿主程序及 Python 23 项通过。Python 中出现的 BIOS/UEFI、TCG/KVM 是测试桩输出。
- 配置/文件前置拒绝 13 项：代次环境缺失、make 覆盖、非法开关、无 IPC/授权框架/受保护控制台、缺件、软链接、硬链接、319/321 B、可写、开放目录。仅用严格全零的 320 B 不可部署反例测试开档链接；COFF .text 长度 0、只读 .rdata 长度 320。OUTPUT 开关为 0 / 1 时开档 701440 / 709632 B，回到默认后与首次关闭一致。相对基线关闭态 699904 / 707584 B 的 PE 分别只有 8 个差字节，均在实际 CodeView GUID 内（起点 602016 / 609280），未宣称 PE 全量同哈希；process.obj、mrdsh、mrdargs 分别同哈希，关闭态无登记符号。
- 代次进入 UEFI 优化对象编译：1 和 u64::MAX 通过；缺失、空、0、前导 0、正负号、空格、全角数字、尾字、换行、越界及回绕别名、超长共 15 项拒绝。与独立登录候选补丁 d92b5f6c5bee9cddd031807e63968d26d58028028d195f5c66e85b163c2bb837 组合，登录 pin 关闭、收件箱只用全零反例，收件箱打开 / 关闭链接 789504 / 787968 B；此行仅为附加链接检查，不属于主仓单独运行。
- 宿主 GCC -O2 + UBSan 和 Clang -Oz；各跑 A/IPC、B/IPC+OUTPUT、B/IPC+OUTPUT+TRACE 三种逻辑组合，每组 36 场景，另各 1 全零反例，合计 218 场景通过。每组 1058 次静态和运行时谓词核对（含 320 项逐位变化），22 次成功发送、9 次有效收件、13 次失效直接唤醒、0 次救援唤醒、12 次人工时钟切换、46 次脱栈释放、24 次会话释放。TRACE 只为宿主逻辑，不是 PS/2 实测。
- 实际链接 C 启动登记路径、原调度器、内核调用分派、SPAWN/WAIT、FIFO 和映射事务及宿主编译的 mrdsh / mrdargs 原代码；真机层、底层映射、终端 I/O、服务与已认证会话、存储开放探针和后续签发登记由夹具代替。正向策略仅存在于宿主静态测试夹具。程序源码在宿主运行，未执行来宾 ELF。真实程序摘要核验基于测试构建生成的独立 ELF。
- 另将未修改的 reader.rs 中真实 os_installed_init_source_open_v1、os_installed_publish_v1、os_installed_stop_v1 链接到宿主登记链，只将对象的其余定义局部化以免同名。两工具链各 12 例通过，逐字节同日志：无提供方导致发布失败或显式 stop 后，均不再开放登记；另测首 PID 后、抢占保护中、重复登记、策略检查与六个客户端场景。这里检查的是真实存储登记窗口，不是挂载成功。
- 关键段：mrdargs-ipc abc 输出 abc 加 LF，8 B MRA1 回执，Shell 返回 0；WAIT 首次取消时 1 SPAWN / 2 WAIT；重定向冲突先拒绝再允许下一条合法命令。24 B 无委派及 46 B 身份不符各为 Shell 126，零 SPAWN、零发送；模拟交付后篡改回执时 Shell 125。登记重入、重复、已发布/迟到、已有来源、上游失败均未放行。全零输入在终端和签发者前被拒绝。

## 执行与修正

在独占的新目录执行，Make 共同参数 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328。先 make -j2 check，再 make -j2 PROCESS_TASKS=1 SERVICE_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 INSTALLED_AUTHORITY=1 PROTECTED_CONSOLE=1 INSTALLED_LOGIN_FILES=1 INSTALLED_COMMAND=1 INSTALLED_COMMAND_IPC=1 INSTALLED_OUTPUT={0,1} installed-root-programs。开档仅在私有反例目录设环境代次，增加 INSTALLED_COMMAND_POLICY=1。宿主重放顺序：bash qa/baseline（基线）、bash qa/compile、bash qa/deploy、diff -u log/predeploy log/back-to-off、bash qa/generation、bash qa/matrix。组合只另加 TRUST_RDSEED=1 INSTALLED_LOGIN=1 INSTALLED_LOGIN_PIN=0 INSTALLED_OUTPUT=1。补充登记窗口在夹具副本依次 python3 source-guard.py、按两种编译档执行 bash qa/build 并分别重放 18、19、20、21、27、28、32–37。源脚本清单摘要见下。

早期失败均保留结论。原型导出只读静态符号与 forbid(unsafe_code) 冲突，改为有明确安全边界的 unsafe(no_mangle)；最初逐件全哈希相等假设失败，改为解析 PE 并逐字节证明唯一差别在 CodeView GUID。宿主夹具曾误含另一 main.c，又因比较有符号与无符号值触发 -Werror；均修正后重跑。第二版曾在目标优化 --emit=metadata 及 --emit=obj 错误接受 u64::MAX+1，已废弃；最终版逐次乘加前显式检查上界，重复两轮 17 例通过。

## 日志 SHA-256

以下为原日志或按注明顺序直接拼接原日志的 SHA-256。只记录关键段和摘要，不含构建件或全量原始日志。

- 重放脚本 SHA256SUMS：`6d62be1ccb8bb28d10274181a4136bbbe5ee398e06ceedc9f6edbcc1b259d407`
- 文档链接与重放脚本检查：`049c4f251738523ecb4e543120564876c18d2c468b9b2174893296e484ecec95`
- 基线 check：`a5e9117fece4661934bf12035ac2e09516d60689bbd27826b2551fccb34d7158`
- 候选 check：`e780c41b004fd538fae65e9c27296e3cbbeb2f646a69e5d05a7d5809868d3690`
- 基线两档构建 0、1：`732690b79e12bb747922ac9fe104e572b62ce6b20bdedd6eb9a2b6a052903e55`
- 候选首次关闭两档构建 0、1：`7df63114a61e5d485b34b64c7e8f804eb34d8d1870d87a2ee2d87d9c07794d7a`
- 拒绝 13 项（摘要）：`709444996fa9314b3e45b23133b94bae4f591b999daa7d8ba0a03364ed8756f6`
- 拒绝 13 项（no-* 文件名字典升序）：`7301697b7a76b2e29ebb2dabdd5088d3402aea6630f29cd3555f64509bb89323`
- 全零反例开启构建 0、1：`4d11a7ab917f1f6fd5217dd17fe345b4f3f6581c4b6650535d011558adf6c2fa`
- 切回关闭构建 0、1：`582ceb7f150bfbcab63d4020beb91dc2f07a43812d25d588937b0004bcb894ef`
- 链接及 PE 差分：`ea29a31c483b02df86d260e04345c4f6132dc3fde9916385c529b5b738634929`
- 组合链接 1、0：`7950b5ec01a30805f3fc224cca104b05f1e299be08878f499dcfd10298a2be56`
- 组合摘要：`6ea9e6606a81fc81d8f03b83afa4102cfc6db12366b56a53d4f3f4e88ba9f514`
- UEFI 代次结果：`07038a1db0649b71d811202258868daab1859f0772e48d21ffb531728d29dafc`
- 代次编译日志（generation-* 文件名字典升序）：`62e1a8979d6448e271fe05394cb92cafe71515e466384b1efd8e148885f5cf1b`
- 宿主矩阵输出：`7a28149047cd80e383ae28fec03a104a7199d040e8f5e09041dea79990314358`
- 矩阵各档编译（candidate-*-build 名字典升序）：`bcafa56c9333ad865f51939d5b494d1a7dae23ec549291a80ab4cee56fd86c21`
- 六组常规场景各自日志均为：`0dfd761364cfe6e0bc7517bd4c90ccccc0314b5334ee18fe015d112f8f8c6223`
- 两组全零场景各自日志均为：`58fde2104a191699e7131f73ac1245747233828aece55e1a0dd8b058a21f1061`
- 真实登记窗口 GCC、Clang 构建：`066ad989d0aa9209054a03bc9c18382fda32aecafc719ab56f6a605b33bb15d8`
- 真实登记窗口两组各自日志均为：`1a0d00be4c42a20ca490080d65a47a646c3944987fecfdc1961487bfe29f7471`
- 原型导出错误：`3052c585f7c1b1479ab39b4fe08a3719c917e6a8b05c3d735366e6ae0f82edd4`
- 初始 PE 全哈希不等：`377e2290612df939cb2ec2fcb77b3956b1750d6ec5329f5cfcdd14e21de7c5fb`
- 早期夹具头文件路径错误：`111410f923db90002cb0665c6fc019da078cfe1546d89edf08546cef1feb1640`
- 客户端夹具有符号比较错误：`36700ecae105f160a3338831d547346619d1913c8d05e87d97bec37f585c92af`
- 旧版代次错误 metadata：`050494897b0e7da7cb33c58f769a529ad3e7095acef4f19a581cb31b97983d27`
- 旧版代次错误 obj：`a861a4b02baf5745c7b62164ec1e335ba2218ebf39b0094e2f962f74eeb43549`
space reject
non-ascii reject
suffix reject
newline reject
overflow reject
alias-one reject
alias-generation reject
twenties reject
length reject
36 cases, scope_checks=1058 sent=22 recv=9 immediate=13, rescue=0, switches=12, frees=46, releases=24
candidate-gcc-2-bad
1 cases, scope_checks=0 sent=0 recv=0 immediate=0, rescue=0, switches=0, frees=0, releases=0
candidate-clang-z-ipc
36 cases, scope_checks=1058 sent=22 recv=9 immediate=13, rescue=0, switches=12, frees=46, releases=24
candidate-clang-z-both
36 cases, scope_checks=1058 sent=22 recv=9 immediate=13, rescue=0, switches=12, frees=46, releases=24
candidate-clang-z-trace

## 最新主仓候选的独立复验

主代理独立按完整提交 f81c094 检出，核对七路径差异 hash 和候选索引树，重新生成目标程序。在 UEFI 目标用完整生产源编译 17 种代次组合；宿主实际登记、调度、收件箱事务和客户端另运行 218 次，均符合预期，两组原始日志与上面的 UEFI 代次结果／矩阵输出完全同摘要，不叠加。另从同一源抽出纯解析函数，在 Linux／UEFI、O2／Os 各做 3 通过、11 拒绝的独立边界复核。

缺少独立策略文件时构建明确拒绝；私有全零无效反例链接两个部署档，未使用授权材料，未封签、未启动且验后删除反例文件。独立 `make check` 5 C + 23 Python 通过。以下仅为原始日志摘要、构件摘要和必要结果；无实际站点、器件或来宾验证。

```text
71858f8f4fa0a7e546754e56ccbf45c0aca6bca35142d2d7bcffbedd64a127ab  invalid-only template, OUTPUT=0
ecc88ebc8fb1dc0c19227b3183d592d6e5de8c46f776450fed5f728665dc0c9e  invalid-only template, OUTPUT=1
0f4b4f775dda1cc2e120025df483614eaab8720b4755369af50827a05eb1b41  independent integer boundaries log
e1456eddcad9b0a21e6f2fba5778001a948b80d65ba10bf9c22a714dbafddd4b  independent check log
954de2a5fc01a79a0a5b17fe9e2fa4b2c57df671d05e89437a59591da899c01f  independent invalid-only link 0
c09afd6a28b3983d0e11b8a56150525421189f45f10d623ca0a9e795caa21b18  independent invalid-only link 1
5547d293f0fbbdf89154aa82994bdaa6ff4c429249bf6ad3175a4e0da0386078  independent missing-file refusal log
```
