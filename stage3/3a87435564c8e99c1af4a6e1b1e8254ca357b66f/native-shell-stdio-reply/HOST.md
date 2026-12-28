# 3A-2 / 3A-4：原生 Shell 的标准流返回值

2026-12-28（UTC+8），Linux x86-64 容器，**宿主合成回包和静态链接**。主仓提交 `3a87435564c8e99c1af4a6e1b1e8254ca357b66f`；对照基线 `2a8eaa68923ecf6c183f86cda4b2d07f360e9838`，独立候选源码树 `5b3b797f23968e83c9e135aa1d2e6082eee98a5d`。只改 `src/user/shell/loop.c` 与同目录 `README.md`，未改 SDK、内核或调用布局。没有运行目标 ELF、虚拟机或真机，不涉及加速、实盘、登录、终端授权或实际文件事务，无截图。不作为用户进程、普通 Shell 登录或保存文件的端到端验收。

## 差异和结果

- 以 `docs/native-process.md` 的 D-028 v1 和 `src/kernel/native_abi.rs` 为准。错误须为 1–16 的完整状态且返回值为零；成功 READ 可为零（EOF），非空 WRITE 成功值为 1 至本次请求长度。内核纯值判定已有此约束，原问题在 Shell 消费端，不增加另一套 SDK 接口。
- 旧版对错误携带非零值或未定义状态的 READ 直接上报原状态；WRITE 将这类回复归入普通写入错误。非空 WRITE 报成功但零进度或超过请求量时，原版已有“操作结果无效”诊断，命令状态却是普通写入失败的 1。新版 READ 返回 `MSH_INPUT_V1`，此类明细改为 `INVALID`，保留半行和上次状态，独立前端遇到输入失败仍退出 125；畸形 WRITE 报协议错误 125，合规错误（包括 CLOSED、CANCELLED）仍报 1 和原错误。短写只写余段，失败不重复已写前缀。
- GCC/G++ 14.2.0（-O2、UBSan、错误即停）及 Clang/Clang++ 19.1.7（-Oz），各配 Rust 1.85.1（-C opt-level=2 或 z）。每档先用 SDK 发布副本构造 C/C++/Rust 调用字：READ、WRITE 请求长 0–257 共 516 组一致，4 组非法长度均拒绝；独立 Rust 纯值编解码器核对 172,032 个返回组合，74,240 合规。包含全部合法请求长、0–257 数量、高位数字、合法和未知状态。这里并未声称 SDK 新增了传输或校验库。
- 每种宿主编译器 × 标准流、command、output、ipc × 主机名开关 × 单调时间开关，共 32 档。每档实际链接前台循环、解析器和程序前端，外部调用由同步内存回调提供，仅走标准流或测试暂存回调，绝不发起进程、服务、IPC 或磁盘操作。**每档** 98 次 READ 中 82 次形状不合规，旧版 75 次明细不符，新版 0 次；396 次 WRITE 中 332 次形状不合规，旧版 332 次状态不符，新版 0 次。其余合法错误和已正确处理的非法输入均保持。旧版 `prior` 断言复现上述差异，不表示旧行为通过。
- 每档还核对 198 次内存暂存失败只放弃一次、197 次前端入口错误返回和诊断、275 次正常序列（1–1024 B 输出样本，跨 256 B 分块、不同短写上限、LF/CRLF、末行无换行、空输入和完整暂存）。每种编译器另核对 160 组 CLOSE/WAIT 私有错误分类，行为不变。开启单调时间的档另用三条 `uptime` 输出回归确认：合法短写仍正常，非空写的零进度和超量改为 125；先前按旧提交记录的 1 仅适用于当时版本，未改写历史证据。
- 三份独立导出的源码（旧版、未加 noinline 的初稿、最终候选）都通过 `make all check iso usb sdk-dist` 和独立 Shell 构建：五个 C 程序正常退出，Python `Ran 23 tests ... OK`（包含脚本单测，不是实跑 QEMU）。默认 EFI、BIOS、Live EFI、ISO、USB、受控测试盘、early.img 和 17 个 SDK 文件共 24 件的相对路径及 SHA-256 清单完全一致，清单 SHA-256 为 `b6154d27631340ab2e6adcb4245aea406dc50b80e3e68c6f4a646bf05b98d63c`。
- 16 个独立 Shell 文件为 0444、三段 R/RX/RW、无节表的 x86-64 ET_EXEC，入口在 RX，RW 仅零填充，未超过 64 KiB 文件及 5 页私有区上限。初稿仅有 output 与 command-hostname-uptime 两档由 16 KiB 跨至 20 KiB。用正式 Clang -Oz 参数比较错误路径共用方案，最终仅给既有 `fail` 加 noinline，两档均恢复 16 KiB，RX 段末分别余 51 和 67 B。加属性前后的整份宿主结果一致。最终 16 档文件各与自身基线等长，但摘要全部改变，**不能沿用旧部署配对**。
- `installed-root-programs` 静态配对 **16/16 均通过**：标准流、command、output、ipc 四个前端分别不带查询、只带 hostname、只带 uptime、同时带两者。逐档检查内核模板与对应离线工具，两者在候选 16 份摘要中都恰好只含所选这一份，基线 16 份均不出现；每个 `.mrdroot` 逻辑 256 B、原始 512 B 全零。只做编译、链接与逐字节检查，未执行打包或封签。
- `git diff --cached --check`、补丁正向及反向检查、三个脚本语法、Shell 说明 5 个标题和 22 个相对链接（含 11 个锚点）通过。

## 复核

Q 为本记录测试文件目录，O 为仓外空目录（均用绝对路径）。B、F 是基线与候选的独立干净源码目录。GNU Make 4.4.1、LLD 19.1.7、NASM 2.16.03、Python 3.13.5、xorriso 1.5.6。环境中提供项目的 x86_64-unknown-none 和 UEFI core；如使用单独目标包装器，仅将 `RUSTC` 指向该包装器，宿主 `rustc` 仍用原工具。此处已缓存 Makefile 固定的 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 目录，设置 `TOOLS_CACHE` 指向该目录，由 Makefile 重新核验 11 份 SHA-256。构建用 `VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328`。

```sh
(cd "$B" && bash "$Q/build.sh" "$O/base" && bash "$Q/host.sh" prior "$O/base-host")
(cd "$F" && bash "$Q/build.sh" "$O/final" && bash "$Q/host.sh" fixed "$O/final-host")
cmp "$O/base-default.sha" "$O/final-default.sha"
(cd "$F" && bash "$Q/pairs.sh" "$O/base-shell.sha" "$O/final-shell.sha")
```

初稿（日志名 new，树 `e3fc362649ced12e778b1ae0a247036112ed945d`）是最终源码仅去除 `fail` 的 noinline 和该注释，复用 build.sh / host.sh fixed。形状检查和实际回调互为独立验证，次数不按重复编译累加。关键日志：

```text
gcc sdk_call_parity=516 invalid_requests=4 reply_shapes=172032 accepted=74240 OK
gcc pending_classifier=160 OK
基线 gcc stream host=0 uptime=0 read=98 malformed=82 mismatches=75 write=396 malformed=332 mismatches=332 abandon=198 entry=197 normal=275 uptime=0 OK
候选 clang ipc host=1 uptime=1 read=98 malformed=82 mismatches=0 write=396 malformed=332 mismatches=0 abandon=198 entry=197 normal=275 uptime=3 OK
paired native-mrdsh-ipc-hostname-uptime/mrdsh ELF 20480 template 659968 zero-root=256/512 shell=1/16 prior=0/16
```

全量日志与 Shell 摘要清单只保留 SHA-256：

```text
75aef033d0c751b295d36d3eb95e04315f05b3ff17b35fdf4a24e728c876e47b  base-build.log
69b03f9d16f9d07a83de4d48ab8d70830045aabc55eff6c040a23868250c39fd  base-host.log
3131710163f0c9edc5fb573146bcd99feb46d754da1eeace82102a52f60cadb3  final-build.log
e874da009f3edf8c9cfb917c06d310f7783e67ba2869b88d3c0d2a9fc7010c8d  final-host.log
315ae54ecc0a0c4517f3e92b0b047e1a731e2a6b22ef9e68e71d07a5f2ddcd02  final-pairs.log
980f262db74e85840e09104c335010397be3e5137a088eea0c629deca119f034  new-build.log
e874da009f3edf8c9cfb917c06d310f7783e67ba2869b88d3c0d2a9fc7010c8d  new-host.log
9a70001e4e295e83fd299652b15f2833ffecf53d40e67c0682629dfd4acd1e22  profile-size.log
58bfbf2abd2d3575fccc342595544df76151c741bba3bf490b6b73905fcbab9e  review.log
4f843b690695e36cfe8e1b7e88c590a06fae014dbfe1b1f6777803c2afe9ceb8  base-shell.sha
a4a3c72ebb374b392cb24039ae250c377ac73644295823b4793f5c86dd486493  final-shell.sha
a9c032136833e0435538d5a423d59abb260ab8338e9dc05d0d0b558b1f864f05  new-shell.sha
```

发布复核：根代理在独立干净检出按冻结测试源复跑基线及候选各 32 档，完整输出分别与上表 base-host.log 和 final-host.log 摘要一致；没有执行来宾或核准材料。
