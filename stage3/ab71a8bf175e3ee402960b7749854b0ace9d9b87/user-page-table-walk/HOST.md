# 3A-2 用户页表复核：空槽分段遍历（宿主）

2026-12-28。基线主仓 `c5b4e1b4ffb6e1016bae0a74c603a7f40354c278`，只改 `src/arch/x86_64/user_tables.rs`，独立候选树 `c127ee16b10836ad8536b4f73bee7f74c77d4b93`。这里的结果只对应上述两份源码。无来宾、QEMU、KVM、实盘、服务启动、登录、部署授权或图形输出；不附截图。不能由本次测试认定首条挂载 READ 超时的根因或修复效果。

## 仍然检查什么

原实现对每一个叶表槽调用一次 `next_if`。现仅对本表未走过的范围定位下一个**精确对齐**的账本项。每一段预期为空的槽仍逐项调用原 `read`（`read_volatile`），且仅接受 0，与原 `same(actual, 0, true)` 一致。下一个在本表范围外、错位或重复的地址留在原位置；不丢弃它，不提前终止本应继续的读。匹配时仍用 `same`，只有核对成功才移到下一项。表尾不读第 512 号槽，余项仍拒绝。

`j` 从 0 开始；合法匹配时 `j <= end < COUNT`，其余情况 `end == COUNT`，因此读空槽或非空槽时下标均小于 512。仅在对齐和上下界检查通过后做地址减法。不改抢占保护、根状态、帧类型和所有权预检、全部祖先、只读和可写叶的 A/D 规则、权限、终端、认证、任务复核、调度或期限。无跨调用缓存。候选和基线仍通过 `Store::find`、已安装映射的存活核对和 `Map::build` 使用同一检查。

## 重跑

Linux x86-64 容器；Rust 1.85.1（UEFI、宿主及项目要求的 none 目标）、GCC 14.2、Clang/LLVM/LLD 19.1.7、NASM 2.16.03、Python 3.13.5。构建缓存按 Makefile 固定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 校验。对前后两份干净源目录分别运行第一组；另用两份独立副本分别运行第二组。无需执行部署工具或固件的步骤。

```sh
m() { make -j3 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 "$@"; }
# 第一组，各自的仓库根目录
m all check
m PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 installed-root-programs
# 两份第一组目录均准备好后，在本记录目录中运行
python3 tests/run.py /path/to/before /path/to/after > run.log 2>&1
# 第二组，各自的独立仓库根目录
m all check build/live/bios-kernel.inc
m PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_WAIT_DIAG=1 NATIVE_HANDLES=1 NATIVE_WAIT_IPC=1 all check build/live/bios-kernel.inc
```

## 差分与边界

运行器校对两版源码和共同前缀，把基线 `intact` 原体仅改名为 `before`，二者共用同一份内存。使用原 ELF 规划器、`Map::build`、`Map::discard` 和页表读写；帧分配、类型、内核根查询均在一块按 4096 B 对齐的私有宿主内存模拟，不安装页表，不执行 ELF。跟踪档只在原易失读前记录帧与索引，同时从独立的顺序表逐项核对根查询、所有权检查（含类型）及读序列或首错前缀；不记录用户内容。普通档不插桩，仅比较结果并做宿主计时。

- `rustc -Copt-level=s/z/2` 分别跑跟踪档（开溢出及调试断言）与普通档。6 档每档均为 261 个布局，14,944 对，接受 446、拒绝 14,498。每个跟踪档**每一侧**在这些调用中核对 39,883,907 次逐槽读、709,586 次帧类型/所有权查询；不含装配、回收和基准计时。
- 5 个本次构建的真实程序文件只作离线输入，前后逐字节相同。另有 255 种映像表非空子集和跨表布局。对 mountd、全表和跨表三种布局逐槽作第一处不匹配（共 13,312 项），另查 512 组标志位、735 组错位/重复/乱序/缺表/越界/残项、103 组帧所有权失效，及空映射、根不可用、账本空洞等。非空叶容许 A，仅可写页另容许 D；含两侧栈保护页在内的空槽仍须全零。

```text
layout mountd tables=2 leaves=6 empty=1018 volatile=3072
layout full tables=9 leaves=68 empty=4540 volatile=6656
layout crossing tables=3 leaves=6 empty=1530 volatile=3584
```

## 目标代码和宿主测量

`src/resources/resources.mk` 的 `MRD_INIT_RUST` 实际为 **-Os**。脚本确认前后两份手工交叉编译的 COFF 分别与各自构建的 `boot/space.obj` 字节相同，并在 `kernel.map` 核对链接来源。该对象的 llvm-size text 为 7,675 → 7,628 B，data/bss 不变。普通 `all` 的非部署 `user_space.rs.obj` 为 -O2，text 为 6,346 → 6,435 B。额外的 -Oz 交叉编译只作对照，原来逐槽外调 `next_if`，现在不再逐槽调用。

仅数 **已有后继非空叶、仍在一段空槽中间、当前读取为零** 的一次循环。脚本只在命中已复核的两份对象摘要时，按相对于 `Map::intact` 的偏移重算。原 -Os 已内联 `next_if`，但 1f2–20c、22a–233、25b–25e、267–289 路径仍走 25 条 x86-64 指令；候选 243–254 走 5 条，仍逐槽读且出错即退。不是整个函数的指令数、CPU 周期或五倍加速结论。

```text
243  cmpq $0x0, (%rdi,%r15,8)
248  jne  0xa6
24e  incq %r15
251  cmpq %r15, %r12
254  jne  0x243
```

以下仅为 Linux 宿主原方法前后配对，非上述 PE 执行数据。普通档使用 `CLOCK_THREAD_CPUTIME_ID`，先预热，32 对交替先后顺序，每侧每组连续 1,024 次完整复核。下表给 -Os 每次复核纳秒中位数和逐组“旧 ÷ 新”比值中位数及范围，二者不能相互反推。共享容器有明显波动，含反向样本，只作辅助证据。

| 输入 | 旧 ns | 新 ns | 配对中位数 | 最小至最大 |
|---|---:|---:|---:|---:|
| mountd | 6498.2 | 4112.9 | 1.581 | 1.061–2.143 |
| init | 7308.8 | 4812.9 | 1.569 | 0.372–7.869 |
| full | 58280.8 | 23451.4 | 2.177 | 0.359–20.736 |


## 构建与执行记录

所有 `all check` 均通过五个宿主测试程序和 23 个 Python 用例；后者的模拟启动参数检查不表示运行了 QEMU。未封装部署模板 624,640 → 624,128 B。第二组实际 Live PE（不是 476,160 B 的默认维护 PE）及 BIOS 布局均验证原 1,031,680 B 上限：

- 默认：1,018,368 → 1,018,368 B，候选余 13,312 B。
- 显式父子 WAIT/IPC：1,029,120 → 1,029,120 B，候选余 2,560 B。

原始合并日志仅留 SHA-256（前 / 后）与结论：

| 命令 | 结果 | SHA-256 |
|---|---|---|
| 第一组 all check | 通过 | `135eb25bf87a827ae1e371b6f56d93495aa72229f5a030d2b01844610de6f7d8` / `05c03f8c1baf5c08e9ecac30f218f4081030282e064b62152ee9f62ab0e793d0` |
| 第一组 installed-root-programs | 通过 | `270f19823a2987e38f2b94711dad9824316d5dee26f0ef2978b73fe9e075f62f` / `b08b3fce08cf72987c9ea4d2c09f7c36db5923b401e63e235e4c9e257692b46b` |
| 第二组默认 | 通过 | `650f9a0fb53c27be52271b57f03c6cd56a25f360a6e971f7a799d69c4867b939` / `06ce327a989a3335a70360418b3d22c03ed89d8857a0c643dd88ffb391bddead` |
| 第二组 WAIT/IPC | 通过 | `6c488ac3de2b90e647da0fa6dbba0446fab8d496601fe7a46d7ed733555ca953` / `c8abb0929416650f8bcc22a6dbf700aefcadbe2b6dd368071659837c5785a323` |
| 手工 COFF s、z、2 编译及反汇编摘要 | 通过 | `7a20a7c3053756dfe6894bc30c83f80de864ced5c82c85850a29709e27967c20` / `d6258de99511418978bfe9f91cddf632e0c34c3ad57fc6d06962c0348167ff11` |
| 宿主差分 1 | 夹具强制转换后的 `<` 被解析成泛型，编译失败；加括号 | `1d3000c2ad041b62917852d934aad9623e210bb7b2d827d476dee0b61344c577` |
| 宿主差分 2 | 基线第 3,141 对的预期顺序断言失败；交换账本叶时夹具未随之重排帧所有权预期，按交换后的帧次序重新计算 | `24f2d0fbff4f1114894cf3d7444c5c2dc2c3fda991630090d7f62f0c2a567a51` |
| 宿主差分 3 | 修正夹具，六档各 14,934 对通过 | `82564e69e6d3ff4f51c167a8ed703bdf04bdf5a848fa12e4bd4c9b7a63386492` |
| 宿主差分 4 | 加中间空洞、最后账本项、缺席表尾项及固定对象的指令路径复核；六档各 14,944 对通过 | `a3b60bd86ba2702a5a7a124b531eab1514c868e536f3bdd1b4536df0bdd3cf13` |

编译阶段还对四种未采用的分段写法做 s/z/2 COFF 尺寸比较（同一编译命令，各档编译均通过，未执行），-Os text 为 7,686 / 7,686 / 7,695 / 7,653 B，均大于所选写法。个别反汇编摘录的 grep 因 head 已取两行而提前关闭，后续运行器直接读取完整输出。四份摘要日志的 SHA-256 依次为：

- `15aa4045e63bd131f100f60c61f4fb18374bb3a0f00bd9560c85ca34aeb36b7f`
- `96daecbb05f52b7177f3746609eff62a54b3bb353ae1e715ae2b4faedec913eb`
- `9c1c28eb908e2fa0ee7e5225543ca80946124f8f7a305cb2a577d240a955bd61`
- `5c1944d43a6c8557e7e078ffffd0d871f95d150ade32163e7686d681e2e63da9`

主仓集成提交为 `ab71a8bf175e3ee402960b7749854b0ace9d9b87`，对应本报告冻结树。根代理从相同树构建并实测了两固件默认与内置进程诊断，范围及串口见 [QEMU.md](QEMU.md)。
