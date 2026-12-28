# 双进程浮点现场诊断：构建与宿主核验

日期：2026-12-28（UTC+8）。主仓基线 `d1a15540742e05c892cf4f6365a47092ad6953e1`，候选 Git 树 `f2e15836d7edca0abc0bf3c78057c79740a6bd39`。主仓实测树对应正式提交 `a4fe3b6b81129ea9bfe21294385f227b732d5690`。x86-64 Linux 隔离容器；Clang/LLD 19.1.7，Rust 1.85.1，NASM 2.16.03，GCC 14.2.0，GNU ld 2.44，Python 3.13.5。这里没有运行 QEMU，宿主计时、模拟查询及合成账本均不作为来宾证据；真实来宾日志另计。

## 构建

使用 Makefile 锁定并逐文件复验的工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。版本 `dev`，每个基线或候选档均在自己的源码树下使用相对目录 `build`。构建操作：

```sh
clock="PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_CLOCK_DIAG=1"
make -j4 REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798416000 $clock NATIVE_CLOCK_FX=1 all check iso usb
# 对照档分别省略 NATIVE_CLOCK_FX=1，以及再省略全部 $clock 开关。
```

初版试编（-j3）Live PE 为 1,033,216 B，超上限 1,536 B，按预期被 `PE exceeds the BIOS payload limit (1031680 bytes)` 拒绝。改为仅在新增诊断档复用现有同步与模块注册表 `-C opt-level=s` 规则后，再构建通过。未改变容量限制或删减模块。验收候选 Live PE 1,020,416 B，余 11,264 B；安装 PE 477,184 B；单 RX 段时钟 ELF 772 B。五个宿主 C 测试程序退出正常，Python `Ran 23 tests … OK`，其中含模拟固件查询而非启动。

```text
SHA256 (FX)
de01fb29679984c31fd3728480fd47719c11da98c1bdab70b7b8d3d0a1429d72  native-clock.elf
9f6a6750e4c39de780d481b5e5d442a763c82154a56527c0ed3ea1c706e6e892  esp/EFI/BOOT/BOOTX64.EFI
25f9b5bcc056e6a9d129c092a1ea23dee1fbb1cc97fd034b94467b53abb000cd  live/BOOTX64.EFI
c99a1f13dc2c6426876a016aedd482ff84bd7fc12163322559a03329a48b3a6d  meridian-bios.img
9e4a0fb084b53373a8390b7778287a391ef1bcbfe33af30a9e5ef18873efb94f  MeridianOS-x86_64.iso
8f7a678bad812f103f0af9324ccc7cef8751da60dfb1e178e6be7e067080fe2b  MeridianOS-x86_64-usb.img
```

单独在同一个临时 BUILD 目录以 `make BUILD=../switchdir $clock NATIVE_CLOCK_FX=$setting ../switchdir/native-clock.elf` 按 0→1→0→1→0 回切。每次 `cmp` 均与对应 ELF 相同；未定义 NASM 开关、关闭档和原父子 IPC 档时钟 ELF 也都与基线一致（SHA-256 `7c07fa26110324b22f40602efae1c45cee6dae7fc6501954215991a541a6fa15`）。开关为 2、缺少双时钟、与父子诊断并用、关闭所需的门，4 种非法组合均在 Make 配置检查中拒绝。新增链接对应唯一标题，代码围栏成对，`git diff --check` 通过。

## 宿主分支与计数边界

- NASM 宿主夹具只取 `clock.asm` 的查询宏和程序体，用本地过程替换查询陷入。在真实 x86-64 上运行浮点保存、清洁、恢复及比较指令；模拟返回 INFO、PID 与 4/8/12 三个 tick 样本，以进程退出状态核对结果。宿主 ELF 测试夹具前两次未生成：跨节相对、绝对重定位提示分别被 `-Werror` 拒绝；仅宿主夹具改回 RIP 相对并显式允许 ELF64 节间相对重定位（`nasm -f elf64 -Wall -w-reloc-rel-dword -Werror`、`ld -static -z noexecstack`），主仓平坦 ELF 仍是 `nasm -f bin -Wall -Werror`。
- 四个合成 PID 各 16 项，64/64 符合预期。正常测量 8；初态 XMM15、x87、MXCSR、FCW 任一不符为 1；建标后改变 XMM2 或 x87 为 2；最后一次返回改变 XMM0、XMM15、XMM7 高半部、MXCSR、FCW、x87 TOP、符号或标签为 3；查询不可用为 0。
- 将原样 `FxWindow` 与读取函数放入两槽合成账本，复用 SDK 调用字。`rustc --edition=2021 --cfg os_native_clock_fx -D warnings` 后运行，穷举两条各五次调用（INFO/PID/TICKS/TICKS/EXIT）的 252 种保序交错，配四组入口与窗口计数。1,008 组、2,016 项逐任务比对通过。无、单向、双向观测同伴分别 48、96、864 组。另验证窗口外切换不计，脱栈前、失败退出、错误 PID、非监督者、外来任务与未正确开始计数时不误报。计数为合成输入，不证明硬件已调度。
- 仅当两条来宾记录同时通过原双时钟条件、`fx=checked`、`0 < fx-switches <= preempted`、`fx-peer` 互指，才说明各自标记窗口内有实际抢占，且两个任务交错执行；不把每次切换的目标推断为另一时钟。该范围不代表异常处理全部覆盖、已安装普通用户准入或完整 S3-CPU-2。

## 关闭档：可执行节相同，不能称整包相同

默认与原双时钟各自对比基线和正式提交，共四次独立 `make -j4`，同样执行 all/check/iso/usb，全部通过（每档 5 个宿主 C 程序及 23 个 Python 用例）。两种档位各自的早期镜像、MBR、BIOS 二阶段、Live 二阶段与基线逐字节一致；旧时钟 ELF 一致。对安装 PE、Live、BIOS 磁盘、ISO、USB 的全文件 `cmp` 在两档都报告差异。逐字节归因如下：

| 档位 | 安装 PE | Live PE | BIOS / ISO / USB 不同字节 |
| --- | --- | --- | --- |
| 默认 | 476,160 B；GUID 从偏移 446812 起有 8 B 差异 | 1,018,368 B；内嵌 PE 8 B、其校验 4 B、自身 GUID 8 B | 8 / 72 / 40 |
| 双时钟（未开 FX） | 482,304 B；GUID 从偏移 452852 起有 8 B 差异 | 1,030,144 B；内嵌 PE 8 B、其校验 3 B、自身 GUID 8 B | 8 / 69 / 38 |

从 PE32+ 调试目录经 RVA 与文件偏移双向核对 CodeView/RSDS；安装 PE 仅 GUID 前 8 字节变化（零基偏移），没有略过整个只读段。Live 再核对内嵌安装 PE 原字节、其 POSIX cksum 和 Live 自身 GUID。BIOS 在扇区 33 内嵌安装 PE；ISO 包含三份 Live 及 BIOS 镜像，另复算 El Torito 引导信息表校验；USB 含两份 Live。除这些位置外其余字节均相等。四个 PE 的所有可执行节（各仅 `.text`）分别与基线逐字节相同。

从对应主仓检出根运行存档副本，两个比较命令分别使用上述两个关闭档的原始构建目录。脚本仅供本批宿主证据复核，不参与主仓构建；比较脚本只读。

```sh
python3 "$EVIDENCE/host-checks.py"
python3 "$EVIDENCE/verify-derived.py" "$DEFAULT_BASE/build" "$DEFAULT_CANDIDATE/build"
python3 "$EVIDENCE/verify-derived.py" "$CLOCK_BASE/build" "$CLOCK_CANDIDATE/build"
```

```text
PASS scenarios 64
PASS streams=1008 task-results=2016 zero/one/both-peer=[48, 96, 864]
PASS before/after-window and failed/foreign/incomplete branches
PASS: exact executable sections and exhaustive byte attribution  (两档)
```

## 记录索引

以下保留完整日志的 SHA-256 与结论，含失败尝试，不附构建缓存或原始日志。

```text
597f2024f5da129ddea41e9538aeb4431e6c0bfd343132263cbafbc0014a93b2  fx-build.log  超限，失败
862f5beb32add7caa0218ae17a8f4aacd601b4a32dad9901e616e07de1f4dcb3  fx-build2.log  FX 构建通过
2df28901057805d45cb384a6ed0ea57a5c34a6e79c8e3ccbb4c9ba3322c0a852  host-fx.log  宿主夹具相对重定位，失败
a85f26602c457685e9c1c6350bd343948844a182837a5bd9c500435857375fb3  host-fx2.log  宿主夹具绝对重定位，失败
c39d81d1026270d43e2b26e4176ada2c2e798f5104ecf4f52872bb7c21ea44be  host-fx3.log  浮点分支通过
0afeb72433df2684d469aceaf58e00974ef95a38fcc3637c05673388b17ab016  fx-observer.log  计数边界通过
beba4292cfc77ce1f2a1c6211f3cc42f7367480a0556c674d62821330ad65d09  switch.log  回切及预期拒绝通过
59befe68f7cdc65bad056f7027426125c5ca57c06ee966fbe7feeea4b895e7a2  default-base.log  默认基线通过
7f61763180a49ef65c6efb79255efcbc9269024157b0e3dfa100dc5738e6b3ec  default-candidate.log  默认候选通过
bbf46e416fc71c3a89b53c904095fb3a1504f106c0ff4f5a0d028acf9cd04db4  oldclock-base.log  旧双时钟基线通过
11bffa58db4e22c236861857093639e8731438dfc55c85cd01baa72cc4616420  oldclock-candidate.log  旧双时钟候选通过
de71fabd4a4c76cc061eabdfca6edabb7b5d7f887d8f4c5cd8e7b67ff58f5936  compare.log  全文件对照：两档各五件不同
bdc1866cc921eff3a9b9e4db191535d38e974b1fcae1cebdbef7291323ca7eae  derived.log  逐字节归因通过
667ff0d0e1cf3156d0ac98c0409e5343b128492115c19eeb2b86b2d032ba7310  curated-replay.log  存档宿主脚本复跑通过
```
