# 普通会话标准流：内核接口与宿主验收

- 2026-12-26 UTC。主仓提交：`e04072e929dc23b5abfca810cc4f4d28fba2c216`；实际测试树 `be542b50f10bba2a7262a218a5b078f8f21dce2c`，基线 `7f63a93831b3cc1d54edeb74495f85198baf70ed`。按树比对，提交消息和时间不计。差异文件用 `git diff --binary --full-index` 生成，SHA-256 `c7d2b3b758d979147c732f367f11fc8c27853b10b6ed56d9f5382fd4663fe72e`。
- **仅宿主及介质结构**。启用 `NATIVE_STREAMS=1` 后，为已有授权的普通会话分配独立真实 PTY，受信内核回调可按本任务密封映射进行 READ、WRITE 和 CLOSE。未接维护 TTY。试验中就绪根视图及登录授权由宿主夹具提供。产品默认不登记提供者、不发标准流、不运行普通 ELF。
- 这不是 CPL3 普通用户进程、普通登录、根卷、用户态 Shell 或文件持久化验收；未动路线图。本节宿主测试未启动虚拟机或访问真盘；实际来宾回归另见下文。`make check` 的 `QEMU accelerator: kvm (test)` 只是工具单元测试输出，不是实际加速或启动证据。

## 复核方法及结果

Linux x86-64 容器，Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2.0、NASM 2.16.03；固件目标 `x86_64-unknown-uefi`。使用 Makefile 钉住的 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 工具缓存并按清单重新校验。每档均为无代码改动的检出；默认之后在同一检出切换原诊断，标准流两档各用独立检出。`H` 为本地宿主夹具目录（不随本记录公开），`OUT` 为新建临时目录。构建和宿主命令在主仓根目录执行。

```bash
common=(VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328)
base=(PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1)
diag=(NATIVE_GATE=1 NATIVE_CLOCK_DIAG=1 NATIVE_WAIT_DIAG=1 NATIVE_WAIT_IPC=1)
streams=(PTY_PAIRS=1 NATIVE_STREAMS=1)
goals=(all check build/live/BOOTX64.EFI)
make -j2 "${common[@]}" "${goals[@]}"
make -j2 "${common[@]}" "${base[@]}" "${diag[@]}" "${goals[@]}"
make -j2 "${common[@]}" "${base[@]}" "${streams[@]}" "${goals[@]}"
make -j2 "${common[@]}" "${base[@]}" "${streams[@]}" "${diag[@]}" "${goals[@]}"
make -j1 "${common[@]}" "${base[@]}" "${streams[@]}" "${diag[@]}" iso
xorriso -indev build/MeridianOS-x86_64.iso -report_el_torito plain
bash "$H/run.sh" "$OUT/streams"
bash "$H/chan/run.sh" "$OUT/ipc"
python3 "$H/check-diag.py" "$OLD_DIAG_CHECKOUT" "$NEW_DIAG_CHECKOUT"
```

各档 `make all check` 包含 surface、boot-map、TTY、console、shell 和 23 个 Python 检查，均通过。除配置校验外，独立索引重放后检查 17 个变更文件、15 个新增或改写链接，没有修改 PTY v1 提供者、SDK、架构代码和路线图。`make -n VERSION=dev ... build/obj/src/kernel/process.rs.obj` 按预期拒绝 `NATIVE_STREAMS=2` 以及开启时缺全部依赖、仅有会话、仅有句柄、缺 PTY 四档。

| 配置 | 普通 PE/B | Live PE/B | 限额剩余/B |
| --- | ---: | ---: | ---: |
| 默认 | 476,160 | 1,018,368 | 13,312 |
| 原诊断 | 482,304 | 1,030,144 | 1,536 |
| 标准流 | 480,768 | 1,027,072 | 4,608 |
| 标准流＋原诊断 | 481,792 | 1,029,632 | 2,048 |

BIOS Live 上限仍是 1,031,680 B。组合 ISO 20,281,344 B，SHA-256 `290bd25c7aa88f1b989b2daff07354d50775d0f8a5667a8a664fc3fb9bf89f05`。El Torito 校验两个可启动项（BIOS 无仿真 4 扇区、UEFI 无仿真 32768 扇区），介质制作后两份 PE 的 SHA-256 均复核一致。以下为本次实测文件标识，不提交生成物。

```text
standard PE    a8766899073dc3c9a08fb6712ef008e7bd95da1fecb1b1252df71f007455c695
standard Live  5212591c237e7a12f1150e9f14907d35949978949083e52592536f385de745ee
clock    PE    795bcd06a1e32d6905a9d5387695bf8cfc1190bebe7e6362dd46cd2887e01caa
clock    Live  4ed7470f1de59e1d7cb6a9d90ab44ac5f84bfefc698d6314398bc44c30fe5288
streams  PE    5f7532c6d6d11f90e8bae0870864d0f026174c7b14b16fad31ad0e37190f6bcf
streams  Live  445217907abcb02378c776b2ed3b76d2b4e0160728914c168346bb672f3b6ae7
combo    PE    589767808930d066f1651a3de9dfc87d664d99fd4627c827f5ee223ae4d83016
combo    Live  48c8b9a28f99f537da0a982daa51df2c24e8497a5e112091bb80516d7dce5346
```

**与基线对照**：默认两份 PE 的 SHA-256 完全相同。原诊断的两份 PE 等长，但严格逐字节比较未通过；不把它们说成二进制相同。`llvm-readobj --codeview` 及逐字节检查显示，新增的两行私有接口说明使原诊断 `main.c.obj` 中三个类型的源码行号各增加 2；`process.rs.obj`、`user_space.rs.obj` 和模块选项文件逐字节相同。普通 PE 的 8 个字节差异均属 CodeView 标识；Live PE 的 20 个字节差异均属两份 CodeView 标识与内嵌 PE 的 4 字节 cksum。其余字节无差异；复核脚本不改文件。

## 受限流与原 IPC 回归

本批宿主测试使用真实进程和 IPC 账本、地址空间、调度器、注册表、PTY 模块及行编辑器。C 夹具只提供静态测试内存、ucontext 栈切换、手动 tick、就绪根视图和会话授权等宿主依赖；即便编入硬件入口，实际进入该入口也会使夹具失败。以下均为**每档**计数，不是多个实机或登录人数。

- 标准流：3 组功能（基础、附事件和调度预算等、再附内建硬件诊断）× GCC UBSan / Clang -O2 / Clang -Oz，9/9 通过。每档 704 个首任务、64 个继承子项、128 个无流子项、8,320 次值分派。核对所有 7 种非空方向组合、模块未装/停用、引用与端点耗尽、无效启动块及任务创建失败回滚。只有通过复核且实际分配的方向可用；父方同栏授权、子方新号、无隐式委派、不转发 IPC 或服务查询。
- 每档 2,272 次映射观测，2,016 次预期无写入；无效跨页尾不消耗输入，短读仅改前缀，416 次短传输、64 次写满，行输入、回显、挂断、已提交输入排空、EOF 及关闭独立核对。64 次取消、96 次截止、64 次就绪优先、128 次权限撤销场景（含 32 次已唤醒但恢复前失效）。首任务退出、注销、根代次和授权变化后，旧会话及下一代均不能取回旧字节。
- 每档 896 次退出收取、896 次宿主调度抢占、5,344 次栈切换，13,325/13,325 帧和 1,025/1,025 IPC 主体归还。等待与回收采用实际调度器；不是硬件抢占实测。
- 原受限 IPC：2 组事件/预算 × 按值或映射 × 3 个编译档，12/12 通过。每档 128 条通道、256 个任务，7,417 条提交 = 7,313 条收取 + 104 条撤销清理，3,766/3,766 帧、398/398 主体归还。映射 6 档各 15,240 次观测、7,107 次仅写前缀、307 次无修改。

## 失败与修正

1. 初始 `3dd460d393b31f8cd0383c11cb19739a0e578294` 工作副本：Rust 缺少 `delivery` 别名；补齐后无运行库目标的数组比较引入未定义的 `memcmp`，改为逐字段判断空租约。能链接后 Live 1,039,872 B，超限 8,192 B，未生成可验收介质。只做目标文件体积和未解析符号对照（`llvm-size`、`llvm-nm`），未选引入未解析调用的存储优化。
2. 在 `74ed260f7b15ff4c8db295905fb5225c2c94f896` 工作副本，标准流选项紧凑编译 TTY、文本、模块服务和控制台后，组合诊断 Live 1,034,752 B，仍超 3,072 B。仅在同时开启标准流及硬件入口时，再对 memory.c 使用 `-Oz`，降到 1,029,632 B。未提高上限、未移除原模块、未修改共享 PTY 实现。
3. 扩充夹具后，只有 stderr 的一档在嵌套保护断言中误选零句柄，导致 `os_native_reply_valid_v1` 不通过。修正夹具选取实际获发的非零号后重新跑全部；没有放宽内核或凭据校验。
4. 此后在正式基线的首候选树 `bdcaf5129a7fa04c3b22a3ab7629356d4edee84e`，宿主 9+12 档和默认对照通过，但原诊断 Live 比基线增加 512 B（1,030,656 B），严格对照失败。去掉新引入的两个无条件包装，改用条件参数；最终原诊断恢复原大小，剩余标识差异见前述。手动复核 Rust 目标时首次漏传内建 ELF 环境变量，补齐后两目标均与基线相同；最终以干净 Makefile 构建为准。

## 夹具与日志摘要

独立宿主流、IPC 夹具 SHA-256：

```text
3ad3ade6b2ee63b61fb2c33b8b3ea4450adfb4d0712757a95a26f3e8f0a8aa25  host/stream.c
981421bb3581a5a31977c437f7d7aafecd880570405c4b04fd046a17cfe3c5bc  host/catalog.c
a84065a13dae933caba16827ce3ef3d219544733e5671a0497dbc9acc414cd03  host/run.sh
8efc86a0921b802f6575a029148b1a05b99e8625adc0526ce6caf0c8a47c9ffa  host/chan/channel.c
e06882d5708b03fb64fc8fb69efb7754b10f789677d95816f76d9474d247b6fc  host/chan/run.sh
```

全量原始日志只留 SHA-256、组名及结论。上文记录关键错误和计数。

```text
d091cd26f1d92d64535338cccd26255b42aae3294e860aadf0bcade025438841  first-build           失败：Rust delivery 路径
d73fa5527959f9868b16f55ff7cbd6d712bc94676aa63cd89716246460ff2e87  revision1             失败：目标缺 memcmp
6074f8095cacd46ddf3768af70c81132a417a6ec56287b27edb110690168609b  revision2             失败：Live 超 8,192 B
accb27e7703bdda8cfe1f363f05867c17d564c2a17ad0a2a043458c3aa39633b  size01                体积探查；有新增未解析引用的方案弃用
e501a2e2cb549a074a0abe3785a6210491d9d716a9bc0085168f646676b58753  size02                体积探查；选独立 C 单元
f2182a8972a797831ae2b9bee19f19176b0a02bf110b65d38d60a6e6e0cc7822  combo03               失败：组合超 3,072 B
57e76d91cdd87cee8ecb73a255fb6839d131de20e37c060fd9a443202c64ec00  combo04               通过：组合余 2,048 B
190eb74aa53a63341a79c8b3db435cddb7f83d10a902bf0cad524d8cc8b43ff0  host01                通过：初版宿主 9 档
c649bea1f59c03addbdfd8ce97c552b8212a8801e9b3a584d800792b4ae4f080  host02                失败：夹具选零句柄
ddb568158f7b48f5c3262528923e597ee37502414d12a19f61d3cf00479e1978  host03                通过：更正后扩展 9 档
c6f5f978644c963092dec47948eb456a8e174cce6cbc39f8149bf39869a540af  docs                  通过：首候选结构检查
32073a4369dd7ad8028a18256d1abf593468a672b2324a958323b74820e0d3c3  reject                通过：首候选配置拒绝
c5ae1bb727daedbb42925099a095b2222226b0221235f9219e164dc3554d13f9  old-standard          通过：正式基线默认
39d10d43d7a30f77040e4b07b793303934b0a0041e8ec7991e108f55f61c5a40  old-clock             通过：正式基线原诊断
030f870d13b19e178eb9bfaba2ffb32e327b0756fa7e297cf7f913b46498fdcc  fresh-standard        通过：首候选默认
4ca001d3e865f759cbf21873b094c3408341a77e02f2a04e752a4fe57d2c3940  fresh-clock           通过：首候选原诊断构建
2932f6879c62a304c6c5489cf0179b32e3e858ae70864bbb74c504ff0264c9fb  fresh-host            通过：首候选 9 档
e222cd0f4520bc3fc27ac597d30425c16710ce6541440c6ee520d105220f2aca  fresh-channel         通过：首候选 IPC 12 档
c43136336e6aadec3b6980a600bd42febddbd2b038420de24e1e48c215aefe3e  compare-standard      通过：首候选默认相同
99d23fb32feb713f7de306a6c859f4a31839946dd362c7f48a468be30fca6868  compare-clock         失败：首候选原诊断不相同
2cdedaf5e484976c4122a55986f2b429fc8868b5c9ade421fe09d8d0ba3d84fb  regress               失败：首候选严格比较
587bdc7c84f544409424e4b80680037d2ff21a0f6dfc310874101198b0d2bc41  v2-docs               通过：最终结构、链接
32073a4369dd7ad8028a18256d1abf593468a672b2324a958323b74820e0d3c3  v2-reject             通过：拒绝五种配置
136b09745b3d6f969cb6285fe861401393902d719a1b53df102c26fe24befadc  v2-host               通过：最终 9 档
52587d4d8a2c186c1f55f0b20e729b7233b531791ee4e2823677d1e18960dd5a  v2-channel            通过：最终 IPC 12 档
2eeaa86d7db359a9aa3b768df61daaed9c2190ad144aa403ac4c2324c2bbcae8  v2-standard           通过：最终默认
48b66a97ab53690b5c771b29ca3d7ce6215d4221afb56b1b745b301119bd321b  v2-clock              通过：最终原诊断
755549c6f88d4220a7bad3ca0a35cdcf2ded3f77f2c67c4f01eeef83a630a645  v2-streams            通过：最终标准流
f59cd059e5816830113950ea175a7c97c73131e1553d5f371e7f77161449186b  v2-combo              通过：最终标准流＋原诊断
1d97a3747161192927776b96a267122c3d6c9e0635e66f06deff6e8e3f28f85c  v2-compare-standard   通过：默认两文件 SHA 相同
fcc283e6f03c20a91b8f41b44992db2e6bb4bda3f76fa6b9938e8dd61b683645  v2-compare-clock      未通过严格逐字节比较；仅标识与校验差异
d5c62e4bd1ee8fa76e0a308d1f6c6b2d6fd35afcc0e1220001218e408c67842c  v2-debug              确认：Rust 对象一致，调试行号变化仅三处，其他差异为零
41e2d85281b73a26291797a8b4c29ca94edaf3cfee6cbbb2f1c31268259084b2  v2-iso                通过：组合 ISO 双启动目录；非来宾测试
```

## 双固件来宾回归（不执行标准流新入口）

2026-12-26 15:08:46–15:08:56 UTC；容器 QEMU q35、单核 TCG、SeaBIOS 和 OVMF，未使用 KVM。候选源码树 be542b50f10bba2a7262a218a5b078f8f21dce2c。仅接只读 ISO，未接硬盘或网卡；前后 SHA-256 一致，写字节、写请求、刷盘均为零，均实际关机。启用 NATIVE_STREAMS、PTY_PAIRS、NATIVE_SESSIONS 及原有 Native Clock/Wait/IPC；EARLY_RUN=0。

| 固件 | ISO 读字节 | 时钟进程抢占次数 | 父/子 PID | 等待/接收唤醒 | IPC 发送/接收 | 退出交付 |
| --- | ---: | --- | --- | --- | --- | --- |
| bios | 1056768 | 2 / 2 | 3 / 4 | 1 / 1 | 16 / 16 B | 2147483652（一次） |
| uefi | 1181696 | 2 / 3 | 3 / 4 | 1 / 1 | 16 / 16 B | 2147483652（一次） |

两个内建时钟进程确有定时中断、抢占与恢复；受控父子成功通信与等待，重复等待无第二次交付。维护 TTY 切换、version、ps、sched 和 shutdown 通过，已回收任务从 4 增至 6。Legacy 关键串口记录：

```text
NATIVE: clock pid=1 timer=4 resumed=4 preempted=2 calls=7 reason=257 elapsed=8
NATIVE: clock pid=2 timer=5 resumed=5 preempted=2 calls=9 reason=257 elapsed=8
NATIVE: wait parent=3 reason=257 exit=2147483652 child=4 calls=9 child-calls=23 wakes=1 result=1 code=2147483652 repeated=1 sent=16 received=16 closes=2 recv-wakes=1
SCHED demo PASS
```

| 全量文件 | SHA-256 |
| --- | --- |
| bios serial.log | `885880d7045fe164ea1fc6a17eda59f68bfb87502bfd2070abc401b8719dca6d` |
| bios kernel.log | `7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81` |
| bios qmp.log | `3811cce98e41da2200117c17a3fe716a53f0f03401d06f9eb0db2068b97a51f9` |
| bios screen.png | `414d126a0cbdbc5121cd42006b9371f01d51bd0f2f725d22fa27b0e94c22808e` |
| bios results.json | `537d505dbe7dc8e1181e6243516769cd93b977ea92ec9c1bb38e66674ee92680` |
| uefi serial.log | `0218856ce4db61df5fbf7c0511b9f4f7159a205b77d20f5cf17d8fbaa448c6a5` |
| uefi kernel.log | `f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb` |
| uefi qmp.log | `b0748b5a3b75a0d8805800b50a97bff3c68a1db7dc7ba6ec69af0351d1267cb3` |
| uefi screen.png | `fd12f2b3d29a9bc26af981225d42457864521ce73f8e760bbf6a1d3075b0b77b` |
| uefi results.json | `16b82bafcce21d8c33da5cc79b026625a096c4691b05d250023fde49a1102034` |
| native-streams-run.log | `acd90a6f79ec63e0d9321834f141b227d4bf92327207a4f55f0f1ba08a085efa` |
| native-streams-guest.py | `89535fcc03e7d283add0a201faea27a8cc9c9467b5f3608635c593cd6a52df42` |

新标准流接口只在宿主矩阵覆盖；来宾未从真实普通登录启动 Shell、未收发新的真实 PTY 标准流、未持久写文件。不以本测试勾选这些条目。首轮 PNG 仅取摘要，后续整合树的两张代表性 PNG 私下交付，公开记录不含镜像、原始日志或验证包。

## 从已发布主仓父树重放并重验

将同一 v2 补丁原样重放于 `4c04320df9a30aafd49b00ce8e94b5b8d34011d3`，父树 `0a16d09e0475fd88f901c778ee67ed4a7ec9aa8d`；最终树 `bf685ed324c446d175c1f0cd27682709c68e591a` 与主仓完全对应。独立干净构建执行组合档 `make -j2 all check build/live/BOOTX64.EFI build/live/stage2.bin`，随后同参数 `make -j1 iso`，五类检查与 23 个 Python 检查均通过。三个内建 ELF、早期 ELF 段、Legacy stage2、模块选项和 process/user_space Rust 目标均与首轮逐字节一致。两份 PE 与首轮相比等长但不完全相同：普通档仅 8 B CodeView 标识，Live 档仅 16 B 两份 CodeView 标识及 4 B 内嵌校验字段；执行段未变化。初次字节比较时未执行打包动作，尚未产生 BIOS 载荷参数；随后正式刻录生成并用双固件来宾重新验证，未沿用旧盘结果。BIOS Live 为 1,029,632 B，距 1,031,680 B 上限还有 2,048 B。

| 整合文件或记录 | SHA-256 |
| --- | --- |
| 最终只读 ISO | `6a8b3ac5c860b5c124a4f402edab4bdeebce904e91c5bf70dcad862b526105c3` |
| 普通组合 PE | `58e25a1a4b6a120d1422c9d7870d61fe607ef55787f715f1da02663d1f31455a` |
| Live 组合 PE | `ce2e2ce0f277f8279a52b79369ae23b238c05537f704ad40b9239cad42c7c158` |
| 干净构建与测试日志 | `3f0dbbdf722b020303cbb504a25e7c55b616a6038b5579f1ac24375933508785` |
| 镜像与双启动目录制作日志 | `7d899a1e3863d1222bc9a5ee0ebfb997a023a7521c4c08a44d0f98a24332de32` |
| PE 差异字节验证 | `842fcedf629390d2d19076c19b0f30339dbd0ca6a822d2c00a8b282d36f55dfa` |
| 首次全文件比较（PE 标识不同且打包前缺参数） | `8a9d3c3a41d8f33651893ab19279dc28b1757c879e5143c1c2ca42f1f450c06d` |
| 最终来宾预检日志 | `4dc99b5193cf605c34da31094cd4cc684e7f3c3046b37662d07177e8b42b6b81` |

## 最终主仓树的双固件来宾回归（不执行标准流新入口）

2026-12-26 15:14:04–15:14:16 UTC；容器 QEMU q35、单核 TCG、SeaBIOS 和 OVMF，未使用 KVM。候选源码树 bf685ed324c446d175c1f0cd27682709c68e591a。仅接只读 ISO，未接硬盘或网卡；前后 SHA-256 一致，写字节、写请求、刷盘均为零，均实际关机。启用 NATIVE_STREAMS、PTY_PAIRS、NATIVE_SESSIONS 及原有 Native Clock/Wait/IPC；EARLY_RUN=0。

| 固件 | ISO 读字节 | 时钟进程抢占次数 | 父/子 PID | 等待/接收唤醒 | IPC 发送/接收 | 退出交付 |
| --- | ---: | --- | --- | --- | --- | --- |
| bios | 1056768 | 2 / 1 | 3 / 4 | 1 / 1 | 16 / 16 B | 2147483652（一次） |
| uefi | 1181696 | 2 / 3 | 3 / 4 | 1 / 1 | 16 / 16 B | 2147483652（一次） |

两个内建时钟进程确有定时中断、抢占与恢复；受控父子成功通信与等待，重复等待无第二次交付。维护 TTY 切换、version、ps、sched 和 shutdown 通过，已回收任务从 4 增至 6。Legacy 关键串口记录：

```text
NATIVE: clock pid=1 timer=3 resumed=3 preempted=2 calls=6 reason=257 elapsed=8
NATIVE: clock pid=2 timer=5 resumed=5 preempted=1 calls=7 reason=257 elapsed=8
NATIVE: wait parent=3 reason=257 exit=2147483652 child=4 calls=9 child-calls=20 wakes=1 result=1 code=2147483652 repeated=1 sent=16 received=16 closes=2 recv-wakes=1
SCHED demo PASS
```

| 全量文件 | SHA-256 |
| --- | --- |
| bios serial.log | `659f44d226a4e873b33b3811ca393b7704f21efd6edfaa769614031a5e070f78` |
| bios kernel.log | `7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81` |
| bios qmp.log | `2beb5c63902372ed47d53cc870031341986376a89609f52acf3409e353dae909` |
| bios screen.png | `60c1cd0b1236378c855638da2c14b32d7a489a6a67754eee959e1fde6f5e56be` |
| bios results.json | `434743e9ddc29eb3ce587a7cec3cd5a1337d187686cbd2279b93ac13f6daf2a5` |
| uefi serial.log | `b7d059bc98c209762154d207e5300d1a95d21f1ed0145c3e6610cbf1d2f2fc7d` |
| uefi kernel.log | `f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb` |
| uefi qmp.log | `6a777eea06c3fadd840acd3d6dc6ac50090cc7849f011c82c3f0f86e95a065b5` |
| uefi screen.png | `82b25f8c05e65a72658de433039695d9224bad908181fd194d9cc3573b93cdf5` |
| uefi results.json | `028b7858408483b730dcc2b41ba8e44524d4a37f326eb6d815ba3e3328d0dfa5` |
| native-streams-final-run.log | `a455b8d3a8fe3182fdb51d9dff1cd1833587e24ec22c6e75802f92defae26b36` |
| native-streams-final-guest.py | `e1c9ce9c0fbffe618a1ba007f29d548067bc096a1c67ccf0321b12aecbd65b60` |

新标准流接口只在宿主矩阵覆盖；来宾未从真实普通登录启动 Shell、未收发新的真实 PTY 标准流、未持久写文件。不以本测试勾选这些条目。代表性 PNG 私下交付，公开记录不含镜像、原始日志或验证包。
