# 受控父子进程单向 IPC：构建和宿主验证

2026-12-26 UTC。主仓提交 `2ede34e48490aec627cd9c4817b31d5450392b3b`，最终树 `397fa0332b6a0a9924a3e9890458b600c0df751a`。基于 `93a6ad70c7aa9c0e774bafece0750f08646b8216` 顺序集成单层创建保护、受控父子、映射消息事务和内建双端；对应树依次为 `733bbf7b`、`86a47ddd`、`d3ec7244` 和 `397fa033`。由干净源码重放，`git diff --check`、五份文档新增及改动行的 42 个本地链接、路线图复选项不变性均通过。

**本记录只涵盖离线构建、装载检查及可信宿主回调。** 实际来宾和截图另记。不加载外部程序或磁盘，不给普通回调、时钟或服务授予新执行权。这里的宿主主任务数、切换和时钟不能代表硬件执行；受控的单对程序不能代表一般应用、服务注册、用户 Shell 或整个阶段。

## 干净组合构建

Linux x86-64 容器，Rust 1.85.1、GCC 14.2.0、Clang/LLD 19.1.7、NASM 2.16.03。预取工具提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 由 Makefile 校验。源码检出开始没有 build；宿主开关测试在另一份检出有意轮换同一 build。FIXTURE 指本轮未公开的宿主夹具目录，三个输出目录均须此前不存在。

```sh
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_WAIT_DIAG=1 NATIVE_HANDLES=1 NATIVE_WAIT_IPC=1 NATIVE_CLOCK_DIAG=1 all check iso usb
bash "$FIXTURE/pair-config.sh" "$NEW_PAIR_OUTPUT"
bash "$FIXTURE/run.sh" "$NEW_HOST_OUTPUT"
bash "$FIXTURE/config.sh" "$NEW_CONFIG_OUTPUT"
```

构建结果 `Ran 23 tests ... OK`、`BUILD_PASS`。Live 余 2,048 B，没有增加上限或关闭默认功能。

|产物|字节|SHA256|
|---|---:|---|
|普通 PE|482304|`badf111ad2befa10db7bda3b3e919f96bb5d18cd91674be103af918e5d08fb7c`|
|Live PE|1029632|`023ffb259b48ef819458a30882f70c7e055cb477d61fe83859c067570a6fe136`|
|ISO|20281344|`011fa8da58ae5dd775e1f9e51c30d09be0b09d7ac145fea1853ff20238803746`|
|USB|67108864|`bfa9b05e5df5eb96966311fc6a510654d6885d43f24dff07bc3d65f4f3015168`|
|内建父程序|621|`2f86a71ac86732c04c44da381a6d89e315e2d92cc866942fc888d19fd3e53d09`|
|内建子程序|494|`8de8c1dbb1621b7b5959a4fc93f8dfe7a67ca3b5ed8409b59dbc889b9068aaaf`|

另在两个干净检出保留硬件门、WAIT 和句柄，改为 `NATIVE_CLOCK_DIAG=0` 并只运行 `all check iso`，各自 23 项通过。树 `397fa033` 保持 `NATIVE_WAIT_IPC=1`，普通 / Live PE 为 481,280 / 1,028,096 B，ISO SHA256 `1102c23a17bc6540efc23120994a58ab67bc1158d080da2041200bf387fd6504`，内建父子文件与双诊断档逐字节相同。中间树 `d3ec7244` 尚无父子通道开关，普通 / Live PE 为 479,744 / 1,024,512 B，ISO SHA256 `a760d7d88053efa507c46ecf5391cf67ca8a683ad62b71a851b5892270ccd034`。两个变体均只测离线构建。

## 覆盖边界和关键结果

- `pair-config.sh` 六次轮换 WAIT、句柄及父子通道。只有全部显式准入才链接父子通道的执行绑定和统计；不授予通道时父子仍是 497/273 B，开启为 621/494 B。每组实际 Rust ELF 解析器均核实单 RX 页、入口与文件范围，和独立 NASM 输出逐字节相同。三种缺依赖和一个非法值均如期拒绝。另用 `config.sh` 七次轮换时钟门与句柄，观察 5 个私有账本入口、2 个消息映射入口和时钟入口按配置出现或消失，另验证三项预期拒绝。
- `channel.c` 直接链接内核 C 调度器、内存管理、Rust 进程账本、IPC v1、ELF 校验、映射和启动块。宿主提供 ucontext、对齐 RAM、计数时钟与设备胶水；ELF 仅为非活动数据。GCC -O2 + UBSan（C）、Clang -O2、Clang -Oz × 基础/扩展 IPC × 按值/映射接口，12/12 通过。每组两对并发，累计 128 条单向通道、256 个可信内核主任务，覆盖 1–64 B、FIFO、全零继承、一次方向委派、主任务栈分配回滚、超时、取消、关闭、脱栈撤权和资源归还。测试没有代替硬件入口或模拟成功的收发。
- 映射组把正常输入放入本任务的数据页，调用 `os_process_native_dispatch_v1`，只用当前任务的只读复制独立观察目标前后内容。每组 7,417 条提交、7,313 条逐字节接收、104 条由接收方关闭清空；7,107 次短消息未触及尾部、307 次无交付保持完整 64 B、实际跨页发送 219 次和接收 5,459 次。复核全部 64 B 目标权限在非阻塞取出之前；同一单核保护内只写固定片段的有效前缀，不再进行可能失败的查询。未就绪时先释放表与映射借用，再登记等待，唤醒后重新校验任务、代次和授权。
- 新父子档另外要求固定内建对象和角色。父方只把待发放的 SEND 本地号列入 40 B 继承表，子方获得自己的新号。父方检查消息中的子 PID、文本和尾部哨兵，再核对完整退出码以及重复等待结果。上面宿主运行的是可信回调而非这两个程序；硬件结果须按主仓受控父子消息章节单独核实。

```text
SYMBOLS trace=1 pair_role=1 wait=1 mapped_ipc=1
ELF_OK image=build/native-parent.elf bytes=621 pages=1 rx=5
ELF_OK image=build/native-child.elf bytes=494 pages=1 rx=5
scheduler_text normal=9934 compact=7136
PAIR_CONFIG_PASS
PASS info=256 observations=15240 prefix_only=7107 unchanged=307 split_send=219 split_receive=5459
PASS open_rollback=1 channels=128 processes=256 startup=256 transfers=116 empty_children=12 rollbacks=12 messages=7417 received=7313 wiped=104 drains=103 peer_closed=25 exit_close=26
PASS grants=257 revoked=128 stale_close=230 full=129 empty=77 timeout=129 cancelled=26 blocked=1867 preempted=824 switches=4055 waits=256 frames=3766/3766 principals=398/398
CHANNEL_PASS
CONFIG_PASS
```

## 首轮失败和修正

A 是较早的独立事务验证，基线 `d083665`、树 `a50b46b8`。分别使用上面相同的共享参数、只开 PROCESS_TASKS/NATIVE_CONTEXT/NATIVE_HANDLES，或另加 NATIVE_GATE/NATIVE_CLOCK_DIAG，干净构建均通过，Live 1,024,000 / 1,030,144 B。旧矩阵仅 GCC UBSan、Clang -O2 两种，8/8 通过。没有将该旧实现当作父子程序验收。

B 合并 WAIT 预览时旧补丁在进程、值分派和空间管理器三处上下文冲突，已按真实角色准入和发布时序重新组合。`b4fde99` 上首版组合的 UEFI 对象可编译，完整链接却报 `undefined symbol: memcmp` 和 `copy_from_slice::len_mismatch_fail`：定长整表比较和紧凑 VFS 产生了独立内核没有的运行库引用。改成分段核对零字段与小端本地号，仍检查全部 40 B。对既有对象比较尺寸和未解析依赖，保留 VFS 原编译方式；句柄档紧凑编译管道，同时开 WAIT 与句柄才对伪终端使用 Rust opt-level=z、调度器使用 Clang -Oz。补充检查组合对象的未解析引用；最终完整链接、开关恢复和宿主复验通过。先前测试中的配置或解析成功不代替这次完整链接。

## 原始日志指纹

|日志|结论|SHA256|
|---|---|---|
|`A/00-objects.log`|初版守卫和映射对象、开关通过|`39574191da334ce1a6df06af1dd4db85a6fa7c99ff63566eb1c2a43cd9aec289`|
|`A/01-host.log`|初版八档宿主通过|`95b467fd379339ec8fa289166e27c84d26413676a0f494dae0e75e31a0231c9b`|
|`A/02-build.log`|d083665 旧独立组合档通过|`18fadd1e69158615cdafaae29aa383e1aee189fb8b09306bc6313f332920b38b`|
|`A/03-config.log`|旧组合七档轮换通过|`246bd1a9f97116d54de176a9b19e7eaec25a8355805a12a096a36769ecebe4c5`|
|`A/04-host.log`|旧组合精确树八档通过|`50ea319b5950d1fa66e0a853dd80605a1bd000da3dd49626e7167e6fbcee90f6`|
|`A/05-baseline.log`|旧映射树重放一致|`a879b6ca176f1708c94843b2f06b90cc4719cd98b4815e7fd97b829319efe8d9`|
|`A/06-docs.log`|旧映射文档检查通过|`814d71ed06d6738302301ee80981c77b69bc774fd2bfd3355c7f9bb3a2bb9b8b`|
|`A/07-build.log`|旧映射无硬件门档通过|`b15ea179e70b952fc5d165c8a6e20eeb87620922c202ee06a6b73f1c0aecc977`|
|`B/00-overlay.log`|WAIT 预览直接叠加冲突，分处整合|`2749fd8d7639c78d11d53095b2020f03ce45b711721dd57c98c0a2c6267fa536`|
|`B/01-objects.log`|预览 UEFI 对象通过，未链接|`c0d07e6185ca229dd07795803b54cb84deeead2691a3fba608a6cb26aeaacdd2`|
|`B/02-apply.log`|b4fde99 叠加到 WAIT 通过|`8c382932ca814b7ad404b3623ab5a242bafc9aff820307c37c683fb43d2846f9`|
|`B/03-combined.log`|旧组合完整链接失败，见上|`6f5884497e71822bea1898f662e163bf47c0422831aa8d9aa1c246474b0c62d9`|
|`B/04-config.log`|旧组合开关和 ELF 检查通过，非链接结论|`e0291b3f8cb1353ce14019c49591878419c552b7a52fff1cced0a1c613319927`|
|`B/05-host.log`|旧组合八档非硬件宿主通过|`11ad6eac524a494549711501ba471ee827dca3edaa0e199dd7ae2506ae34f6da`|
|`B/06-size.log`|体积比较，过滤缺独立运行库符号的选项|`0287391f19bd37e76b463f62255ee24beb675359e9b5acddc566dfd45e8c693c`|
|`B/07-objects.log`|整表核对改后对象通过|`32f3158a077c704be92aa2b239e5549a4d0932381646a5aa544f06f1c6573024`|
|`B/08-scheduler.log`|同步 93a6ad7 及调度器体积比较通过|`90d23449a52de6b2ac5fdae921d9f7d67197e34d50a4ff49f6219d3a4838e549`|
|`B/09-overlay.log`|最终整合、文档和路线图复核通过|`ad0db03ee0ae788ee5f4d049948cab1cadc6c269774fcbf0276b00a4a71f22af`|
|`B/10-build.log`|397fa033 双诊断完整构建通过|`bf9f61cc77d496a4b64822098a604f47d04d334086c8a31487851307b9179d2b`|
|`B/11-replay.log`|自 93a6ad7 四份重放、42 链接通过|`1c2171a799fb77cdc9ee928f91b93f656442c527d52317b459b5f59fed7ce3c1`|
|`B/12-config.log`|最终六档父子配置、四项预期拒绝通过|`135ccaf3b539316562319e6b6c0f504f42e25c908872e3e2e2b5264b3e73b88c`|
|`B/13-host.log`|最终十二档正常收发通过|`03d5c52e21a99580ec03eed100ee0c16e64c4e1b22a38977e46ccd0381aacbf2`|
|`B/14-config.log`|最终七档句柄、三项预期拒绝通过|`d683374d444948276b0a64eb88ceb556c2317e3424a7f14d830a27cdb0a1a970`|
|`B/15-build.log`|正式组合关闭时钟诊断，镜像通过且父子程序完全一致|`3847fd2601ac327c3570193f10a400bfa345ec4c3b836371d25792e7c4177faf`|
|`B/16-build.log`|只叠加映射事务，保留无通道父子，镜像通过|`4f0350ef852bd1f013b0fa1f50cda31bcd20c99c50b1a88bd71c82aeb609a371`|

## 真实父子 IPC、等待与抢占组合验收

2026-12-26 13:42:37–13:42:51 UTC，QEMU q35/TCG 单核，SeaBIOS / OVMF。源码树 397fa0332b6a0a9924a3e9890458b600c0df751a。启用 PROCESS_TASKS、NATIVE_CONTEXT、NATIVE_GATE、NATIVE_WAIT_DIAG、NATIVE_HANDLES、NATIVE_WAIT_IPC、NATIVE_CLOCK_DIAG；EARLY_RUN 保持关闭。ISO 经前后 SHA-256 校验，只有只读光盘，没有硬盘或联网；QMP 统计证实两固件零写字节、零写操作、零 flush，测试后实际关机。到达 TTY 后为 4 个已回收进程，sched 正常使计数增至 6；VT 切换和关机通过。

| 固件 | 父/子 PID | 子调用数 | SEND/RECV（字节） | 成功关闭 | RECV / WAIT 唤醒 | 一次交付退出码 |
| --- | --- | ---: | --- | ---: | --- | ---: |
| bios | 3/4 | 23 | 16/16 | 2 | 1 / 1 | 2147483652 |
| uefi | 3/4 | 16 | 16/16 | 2 | 1 / 1 | 2147483652 |

两个内建时钟进程各确有硬件定时中断、恢复与抢占；实际父子在另两个 PID 中完成授权收发及等待，反复等待无第二次交付。PNG 显示正常维护 TTY 和回收计数，数据、唤醒与退出证据见串口。附 Legacy 摘录：

```text
NATIVE: clock pid=2 timer=5 resumed=5 preempted=2 calls=7 reason=257 elapsed=9
NATIVE: clock pid=1 timer=6 resumed=6 preempted=3 calls=7 reason=257 elapsed=11
NATIVE: wait parent=3 reason=257 exit=2147483652 child=4 calls=9 child-calls=23 wakes=1 result=1 code=2147483652 repeated=1 sent=16 received=16 closes=2 recv-wakes=1
SCHED demo PASS
```

| 全量文件 | SHA-256 |
| --- | --- |
| bios serial.log | `f900eb57e3b5c97372ffb7342d25db381a7735c5b955faa0b3f306fff612e3a4` |
| bios kernel.log | `7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81` |
| bios qmp.log | `340f23e631f2c738a57622fd8886a70b00f6ab3dd1c0bf0f7e0b6e12f9e7f626` |
| bios screen.png | `040bf75ae719c730246ae49018d3114df9edc7e83d21ada8ded01424bbfd83f9` |
| bios results.json | `fd154b5c52ee15656a5534e153a448f0c12fd6a0aedbf57bb1d18e04fb84371b` |
| uefi serial.log | `9eeb1d2c15b5b8bfde809909dbd7aa009a3e402f063f3aa56980c9267ead30c2` |
| uefi kernel.log | `f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb` |
| uefi qmp.log | `74e0f9175c2609a5b83c3e1a49cce97ec9bd4f419f94f2a529a21ec4cb819d54` |
| uefi screen.png | `ca010d81bb783230486fa1ccb7c8237e98904918605ff3d1a4d8cf61f971b5a1` |
| uefi results.json | `a222dc3d451fe7c019bf7881818b5db811fa471f032b16e32033e6f9dc5991a4` |
| native-ipc-pair-guest.py | `a64e43688c4c81ef8d718422ac00625ec51cd59610377c82041a3a0714ce6a16` |
| native-ipc-pair-preflight.log | `9998155c0aab0f6e58d07ece8734f8231c841e0e62722670a1482ca35e2a0da9` |
| native-ipc-pair-run.log | `b364ff3dca23e8974fd69cdc2b8885c2fae3c231cc1ccbd4e4f4cf97ea8d2fff` |

仅两个受控内建端点，未开放任意应用、常规用户登录、标准流、实际根卷或用户态 Shell。镜像、脚本及全量日志不入存档，两张代表性 PNG 私下交付。
