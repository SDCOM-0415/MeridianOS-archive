# D-028：双原生时钟入口，构建和宿主边界

2026-12-26 UTC。基线 `05aee8133c42ec1aec9211bf70a13f84089ee031`，窄修正候选 Git tree `ba27a08b934723f55b9cd9f1e24567d9a12bc4c6`。对应主仓提交由存档所在批次标识。本记录只判定编译、媒体生成、宿主值语义和调度器行为，**不是** Ring 3 或三条主线验收。真实双固件结果另记，不由宿主模拟推导。

## 方法与结果

Linux x86-64 自有容器，未使用硬件加速；Clang/LLD 19.1.7、Rust 1.85.1、GCC 14.2、NASM 2.16.03。每个构建从无旧输出的目录开始，使用主仓固定的 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 工具及既有校验。普通构建与诊断分别执行：

```sh
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_CLOCK_DIAG=1 all check iso usb
```

两档均通过，`make check` 中的 23 个 Python 用例不是实际 QEMU 启动。未改变 1,031,680 B 的 BIOS Live 上限。未生成 tag 或 Release。本批不归档任何镜像或全量日志。

| 配置 | 普通 / Live PE（B） | Live 余量（B） | ISO SHA-256 | USB SHA-256 |
|---|---:|---:|---|---|
| 默认 | 476672 / 1019392 | 12288 | `a169fa8ae6a71ce010fc7da790db33dcb43db5caddca23f151c553c40a746b34` | `56a439f0827d851c6618669867b31e573987e3b9f0bae32a827e281df677fb5e` |
| 双时钟 | 482816 / 1031168 | 512 | `120c472807667919513b53cca799db48961a223829d46e4d0cdcbe10a056f945` | `4a8eff430bbd00143b72b07ec6c4ee8b18b6081e4f4153680fdfb4b0c278e591` |

在主仓根目录执行独立宿主夹具 `bash "$HOST/run.sh" "$OUT"`（输出目录原先不存在）。按两个调度预算配置分别用 GCC+UBSan、Clang 编译运行。夹具使用实际的进程账本、地址空间管理器、ELF 校验、分派编解码、内存分配、IPC 身份、调度器和线程回收；物理内存、时钟、硬件陷入、线程切换由隔离宿主模拟，没有执行 ELF 指令、配置 MSR 或切换硬件页表。四组均通过，每组关键行：

```text
PASS value-only confirmed IRQ flags=128; initial, syscall, exceptions, unknown, other bits strict
PASS host HAL simulation pairs=128 turns=3072 ticks=1536 replies=1024 preemptions=768 switches=1920 collected=256 pages=256/256
```

每组 256 个独立 PID，模拟 1,536 次确认的用户定时中断，768 次由对应样本耗尽时间片并进入其他线程。另加的内核样本会产生真实调度器切换，但不增加用户归因计数。退出在离开原栈并回收后只交付一次。拒绝条件只核内核数据结构，不在来宾触发故障。最终夹具 `gate.c` SHA-256 `feb9033f31820fcc769f2832154c371e33b85bce607be90d4f41ccc43c92a235`，`run.sh` SHA-256 `9b1f893e2b5f28814889724b0cf4ae0d440c33df0e7d016585c3dce5d09fbb4e`。

## 失败和更正

1. 初始原生入口 Live PE 1,033,216 B，构建因 `PE exceeds the BIOS payload limit (1031680 bytes)` 失败。仅在 NATIVE_GATE 档对已有事件集采用 Rust 紧凑编译；未禁用模块、降低保护或抬限。单开 gate 而不打开诊断的中间基线 5875f7d 通过，Live 1,030,144 B，链接入口但两份 PE 均无启动诊断字符串。
2. 重基 5875f7d → 05aee81 保留原有 BUILD.md 内容、仅增一行配置说明。重建两档镜像的 SHA-256 不同，未沿用旧镜像。诊断两份 PE 的 .text 逐字节相同，.rdata 各有 8/20 字节变化；独立时钟 ELF 不变。
3. 原树 `8d54db55c6bc8ca61f286e922a4bb0c498ee2ef3` 的真实 SeaBIOS 初测失败。两任务都以故障退出，内核仍进入维护终端。PID 2 只有 3 次调用，PID 1 有 4 次调用，双方 timer/resumed/preempted 均为 0、reason=259、elapsed=0。此轮未继续测 OVMF。不能把旧构建通过当成来宾通过。
4. 根据 [QEMU 10.0.13 TCG 分派代码](https://raw.githubusercontent.com/qemu/qemu/v10.0.13/target/i386/tcg/seg_helper.c)（571、889、964、1179 行），硬件中断的保存帧可能带暂态 RF。只对已获硬件确认、处理成功并应答的外部 IRQ 分离暂态 RF；初态、系统调用、异常、其他来源与所有恢复现场仍用原严格掩码。此解释在实际复测前只是原因假设。修正前后 clock ELF 逐字节相同，SHA-256 `7c07fa26110324b22f40602efae1c45cee6dae7fc6501954215991a541a6fa15`。没有引入第三方源码。
5. 运行准备中首次直接调用不可执行的本地构建包装文件，未进入 make；改用 Bash。独立工具版本查询 `lld-link /version` 不受支持，改用 `lld-link --version` 确认 Debian LLD 19.1.7；二者均非产品构建或来宾失败。

## 日志索引

每项为全量原日志 SHA-256，保留结论与关键段，不提交原日志。脚本、夹具与来宾证据不进入主仓。

- aa4cb80 初次诊断前构建：超限失败：`ccd6b0130efe435f66f4c7257d125ecbaae802dafabcadf74d81489a886cfb6c`
- 紧凑编译尺寸比对：通过：`75b2d52c0e9ddb358ec15b7166a69dfed70b091046080190779c4936fa57c02b`
- aa4cb80 调整体积后构建：通过：`5fa9e12cf72f55a307cbff282ad4a91425d119007ce8dfe8b3624e41acee0cda`
- aa4cb80 诊断预构建：通过：`f6e8c23b478237d84699ffb3e68b61e2ecc52a3c32751781a8078706ba32aed3`
- 宿主初版四组：通过：`74cb10d6511d017eb272e7e811aaa7a095858ba3b2aed259cd11fe06e38cbeea`
- 宿主聚合计数四组：通过：`5fc4c6c2f2a62d1c323a885607c2bbb55344560597fbe45fbbbe01d1a1e3e4f9`
- 宿主区分内核样本四组：通过：`e89e4e962d538d4d9f6b880fe1eaefd59ef7fcd2c0bb0fd281b77f7389b1c151`
- 5875f7d 诊断构建：通过：`6dff760ec223f72d9a47f93c680b9b69b2510f00203abfa23a3e6245cdb4b3ed`
- 5875f7d 默认构建：通过：`5d083eb17d98b083edfd7cd892f7a6b4c91ac3f518854c721c501ebf12424582`
- 5875f7d gate 无自动启动构建：通过：`074d4120a9d07a06a6fc10bda85a8047d0c8df632a0adae4f4337ec89305bd74`
- 5875f7d 宿主：通过：`d581f9df5ddf62c100fbe7b0881ba8c54f7ecdaf57e1945428e47a3dca7ae6e3`
- 5875f7d 配置和链接：通过：`3a18bfd8817551ca22fe76663dd30cc7216f5598c76a2ebc859cd995bcf48e75`
- 05aee81 旧候选诊断构建：通过，来宾另判：`6f93be3f95ea3da335904d9d1bc49ecbd11471fa7016d2d0b501e4e172edb7dd`
- 05aee81 旧候选默认构建：通过：`a736d0145f6a0124f75c3c593d79852128e723f25d60c22d41320b9b947ba043`
- 旧候选宿主：通过：`fe27cfd8dcdf000efeb87f6e2e973d43be3242e23372afc56ba05513b07e542c`
- 旧候选文档 23 处链接、五项配置拒绝、四项合法配置及原有勾选不变：通过：`ec8114ff7833db888bc762b0a96daeb920b7a89cf65954806043f2179ea85770`
- 旧候选 COFF 15 组 GPR 对称保存恢复、FX、IRET 及配置产物核对：通过；版本查询错误见上：`e355f4e9911b0fddcd37885b8a4a299b9073a7f0db09afee974b395dd3136e9b`
- 诊断重基比较：PE 和媒体不同，ELF 相同：`7e6556cdb78bbc19adc1f6635638f3b278b5de16a79138413d5cb41480b46e00`
- 默认重基比较：PE 和媒体不同：`17f9d14f5d4ac937cb48f6abe787a444d1cc4458820e4f9a1af028419ae94ffe`
- 诊断 PE 分节比较：代码相同、只读数据不同：`db373e6f3ae095b203da5651a2a7ef5c22ed7437c93060c7430265b71cad23c6`
- 暂态 RF 窄修正：四文件差异，ELF 相同：`cd00875c04219e20307a3b7892ca45d4ce02b68a1c5cad991af5431f2a1ef0af`
- 暂态 RF 窄修正：宿主四组均通过：`6a4b1003bb296597c47e5dbb649bb420b1b8c82f611edab9659ca11a30b3ba0f`
- 窄修正诊断构建：通过：`fb641804546af4b08e3201f4e24bda3b5b8e416c1cc1f98255e81cf582e845ad`
- 窄修正默认构建：通过：`2e7e0572101231af536802f58f088cbdb9fed1fec26156e92e894e3bd2dde127`
- 窄修正前后默认镜像及 PE 哈希不同，须使用新构建：`8d49381f9983ea732d89bc8d01b6937a6951f411abf963408e0d084eae0ea9a5`

## 修正后的真实双固件复测

主仓 e35527fc436ad25f66ebf30d877787b97ae81f3f，精确树 ba27a08b934723f55b9cd9f1e24567d9a12bc4c6。2026-12-26 UTC。自有隔离容器内逐台独占运行 QEMU q35 TCG、单核 256 MiB、无网卡、无硬盘、只读 ISO、OVMF 变量临时副本。PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_CLOCK_DIAG=1、EARLY_RUN=0；不引入外部程序或额外权限。
旧窗口失败另见 https://github.com/SDCOM-0415/MeridianOS-archive/blob/a3ef781146e17ca1ff913c03108c9e62427aea04/stage3/05aee8133c42ec1aec9211bf70a13f84089ee031/native-clock-first-attempt/REPORT.md 。补丁只规范化已确认正常硬件中断现场中由处理器保存的暂态标志，保留其他来源、权限及原有校验。修正后的真实来宾可完成同一正常流程。
验收：两个非零且不同 PID，各实际用户态定时中断数大于零，恢复数等于中断数，真实抢占数大于零且不超过中断数，系统调用不少于 5，正常退出原因 257，计时不少于 8 tick。无诊断超时、创建/等待失败或迟到结果。随后维护终端和既有调度、关机通过。未接通用户态 IPC、通用文件访问、普通程序任意启动或登录。不为合并条目勾选。
截图为实际来宾事后维护终端，不能替代上述串口 PID 证据。全量编排日志 SHA256：0714771c4d64c39b398ec540525f5029769b2df90111fc21137efdbb2a7272b7

### bios

窗口 2026-12-26T13:03:10.160128+00:00 → 2026-12-26T13:03:34.024064+00:00；ISO SHA256 120c472807667919513b53cca799db48961a223829d46e4d0cdcbe10a056f945；PNG SHA256 137340453afa59e9bdf0aeaae7397278be884f1adac476611412b91a886520cd（不公开）；退出码 0。
光驱统计：{'rd_bytes': 1058816, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0} → {'rd_bytes': 1058816, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}。
- serial.log SHA256: ddabb43d9a9f0da1e5c8f6546ee7c2ab11f7a6e138ed10f0bcdaaa6808170374
- kernel.log SHA256: 7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81
- qmp.log SHA256: f71811561710e16e355505f80d60d341c08e6daab8cf212196702e9936989659
- stderr.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

```text
Power: ACPI S5 PM1a=0x0000000000000604 PM1b=0x0000000000000000
EARLY: ELF mapped and released; not run
NATIVE: clock pid=2 timer=4 resumed=4 preempted=2 calls=5 reason=257 elapsed=8
NATIVE: clock pid=1 timer=6 resumed=6 preempted=3 calls=6 reason=257 elapsed=10
SCHED cooperative reclaimed=2
SCHED trace=ABABAB reclaimed=2 idle=1 ticks=2
SCHED demo PASS
SCHED cooperative reclaimed=4
Shutting down...
```

### uefi

窗口 2026-12-26T13:03:34.027358+00:00 → 2026-12-26T13:03:50.890690+00:00；ISO SHA256 120c472807667919513b53cca799db48961a223829d46e4d0cdcbe10a056f945；PNG SHA256 9f7f2af06ecc66301fe61954d5b3c6ae91127a2af02fd9d1ffa9d5c3efa46dc0（不公开）；退出码 0。
光驱统计：{'rd_bytes': 1181696, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0} → {'rd_bytes': 1181696, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}。
- serial.log SHA256: 3c32a85b95d6d23f87a59a715f733ea6dd5b5f6e382d8e032536e3b6de617dcf
- kernel.log SHA256: f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb
- qmp.log SHA256: 56c37d6953c122c0050ca70d5be1d04d944c48cc2f65a842378bf941b57299ed
- stderr.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

```text
Power: UEFI ResetSystem shutdown
EARLY: ELF mapped and released; not run
NATIVE: clock pid=1 timer=4 resumed=4 preempted=2 calls=7 reason=257 elapsed=8
NATIVE: clock pid=2 timer=5 resumed=5 preempted=2 calls=8 reason=257 elapsed=8
SCHED cooperative reclaimed=2
SCHED trace=ABABAB reclaimed=2 idle=1 ticks=2
SCHED demo PASS
SCHED cooperative reclaimed=4
Shutting down...
```
