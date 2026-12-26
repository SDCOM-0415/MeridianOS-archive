# 普通会话凭据与进程主任务绑定

主仓提交 `0b22a1bfa0f4ac8bd30f2bc2c104800daf739daa`，2026-12-26 UTC。主仓基线 `4ce153d75e486c84c634e23d93b052a78ba6ab22`（树 `3bb2e0410fc897469884298d8a75cdbab6887a3e`），最终受测树 `bf6abc87e72fd6f8e0b449fbd5acbb8d8ef5b817`，重放补丁 SHA-256 `b53a641999edbc3025906dbf855c856dc1fdc15b322c424d254520e5cb51b312`。独立 Git 索引重放、干净检出与正式主仓发布同树。文档 13 处新增链接及锚点通过，路线图全部 223 行复选条目原样保留。

**范围：内核私有会话绑定、宿主回归、两档干净离线构建。** 真实生产来源未登记，默认关闭，打开选项也不会从只读存储视图、登记名、锁定账户或 PID 取得授权。宿主的视图及批准记录均为合成数据；不验证登录、持久账户、根卷服务、文件访问、用户态 Shell 或真实设备。这里没有使用 QEMU，没有来宾日志或截图；构建检查所示模拟加速器选项不是启动证据。只有独立维护档另有双固件窗口记录；含时钟、等待及父子 IPC 的组合档只做离线构建，未运行来宾。

## 重基与授权边界

- 从主线 `2ede34e48490aec627cd9c4817b31d5450392b3b` 起只采用原会话补丁（SHA-256 `ff2a1dbff9e15ef192a59d5186b7029d07863c7ccf0eddf0116c1eebd9a099ce`），不重复引入已合入的 `create_locked`。按新上下文保留 BUILD、设计文档中的父子和 IPC 说明；普通输入不带时钟、父子角色或通道请求，原通道构造只添加其显式请求。
- 受保护的临时对象只在本模块借用同一抢占保护，复核当前任务、进程、映射、IPC 主体、直接亲子关系、首任务存活、根视图和不可变记录，直到获准的直属子项发布。按值诊断不是以后访问的凭证，不引入通用回调或用户调用。注销只清内核绑定，真实登录服务还须另清会话凭据。
- 前序整合树 `6b1f9fb2b3afac8d65c0a0cfcb66c6f4d83dbc65` 上，默认档和不开会话的时钟加父子消息档分别与对应基线对照，普通 PE、Live PE 除 CodeView 标识与内嵌 PE 的校验值外逐字节相同。不能把这个对照当成最终树的来宾测试。
- 同步已提供只读命名空间的新版主线后，六个相关内核文件与前序整合树逐字节相同，保留存储视图的现有边界；只读部署不提供登录就绪代次。重新执行下列全部宿主、配置和两档完整构建。

## 环境和命令

Linux x86-64 隔离开发容器，Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2.0、NASM 2.16.03。缓存使用主仓固定的工具提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，沿用 Makefile 校验。每档单独干净检出，不复用编译产物。以下 `FIXTURE`、`OUT` 为隔离宿主夹具和临时输出目录；脚本与全量日志不并入报告。

```sh
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_SESSIONS=1 all check iso usb
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_GATE=1 NATIVE_CLOCK_DIAG=1 NATIVE_WAIT_DIAG=1 NATIVE_WAIT_IPC=1 all check iso usb
for suite in run strict/run chan/run wait/run config chan/pair-config config-extended; do
    bash "$FIXTURE/$suite.sh" "$OUT/$(echo "$suite" | tr / -)"
done
python3 "$FIXTURE/docs.py"
git diff --check HEAD^ HEAD
```

前序另用相同的版本和时间选项对原基线及整合树执行 `make -j1 all check build/live/BOOTX64.EFI`；关闭会话的诊断对照沿用第二档其他参数。最终两档各通过 23 个工具检查，ISO、USB 均重读核对 SHA-256。未调整 BIOS 上限或裁剪默认功能。

| 最终档 | 普通 PE (B) | Live PE (B) | 余量 (B) | ISO (B) | USB (B) |
| --- | ---: | ---: | ---: | ---: | ---: |
| 会话维护 | 479232 | 1023488 | 8192 | 20269056 | 67108864 |
| 会话、时钟、等待及父子消息 | 482304 | 1030144 | 1536 | 20281344 | 67108864 |

- 维护 ISO `3ab5df2c98f0b57e04fb206987bad78506d17451fc0810aaf44498e0cd263648`，USB `a43be75c8c17994d3351b42c47a892afa6eb6f3074f83fed83ecad1ce3cd049c`。
- 组合 ISO `bad502ee3a1cd2c1123516a787ef9584583d4505610c4000070b53019703f633`，USB `13ea2dec59b72dd067b2099e3868d3c76ca604691fb1e68d55fa8e856ce165b5`。

## 宿主结果

宿主夹具直接编译仓库的调度器、页和栈管理、进程与会话账本、IPC、ELF 校验、地址空间、原生 ABI。用 ucontext 代替切栈、静态内存代替宿主物理页，使用计数 tick。下面为最终树各组单次计数，不把多种编译配置相加。

- 原会话 4 组（基础、句柄加服务各跑 GCC -O2/UBSan 与 Clang -O2）。未登记、根不可用、没有登录批准均拒绝。覆盖 0–7 个附加组、子项继承只加严掩码、普通创建不继承、撤销、换代、首任务返回和直接退出、提前失效、栈不足后重试。每组 480 首任务、448 子项、64 次回滚，928 个结果全部收取。
- 扩展会话 9 组（上两档加同开硬件门、WAIT、IPC；每档再加 Clang -Oz）。额外核对来源结构、非法记录、代次不一致、已批准元数据改变、子项禁止再次委派、无通道与标准流、嵌套保护拒绝。硬件入口以**一旦触达就失败**的宿主断言作为边界，未执行用户指令。模拟 tick 的切换不能替代硬件抢占证据。
- 原通道 12 组（两档事件和预算、按值或映射、三种编译）。没有会话登记时通道任务不能取得身份。每组 128 通道、256 个任务、7,417 次发送、7,313 次接收、104 条退出清理、3,766 帧和 398 个主体全部归还。6 组映射档另有 15,240 次独立观察，检查仅改写实际接收前缀。
- 原父子等待 4 组（有无私有句柄，各 GCC/UBSan、Clang）。以模拟硬件返回验证 WAIT 的内核逻辑，不经过真实硬件门。每组 196 对父子，168 次收取、168 次重复拒绝、28 个孤儿、28 次超时、56 次取消、28 次创建回滚，4,200 帧及 420 个主体全部归还。
- 在同一输出目录依次切换 9 组会话配置、6 组内建父子和 10 组交叉配置，验证符号、ELF 与组件哈希恢复；3 个会话和 4 个 IPC 无效组合按预期拒绝。

```text
PASS metadata_rejected=19 changed_or_expired=32 grandchild_denied=448 no_extra_rights=928 nested=480 scope=480
PASS leaders=480 children=448 unsubscribed=32 scopes=32 effective=2112 groups=7392 stale_retired=480
PASS revocations=96 dropped=160 cleared=769 direct_exits=32 rollback=64 views=3605 decisions=3604
PASS preemptions=896 switches=3744 waits=928 frames=10912/10912 principals=992/992
SESSIONS_PASS
CHANNEL_PASS
WAIT_HOST_PASS
SESSION_COMBINATION_PASS
```

## 失败与修正

1. 旧补丁与 BUILD、设计文档、进程输入构造上下文不一致，按上述方式重基。旧夹具在基础档通过后，组合档缺少 `os_user_space_native_channel_start_v1`；同步为 `user_space.rs` 编译句柄配置后重跑。
2. 首轮整合树 `ceb3cca682261067d3adb0f437ff1924a349e53b` 的组合 Live PE 为 1,033,728 字节，超出 1,031,680 字节硬上限 2,048 字节。对象比较发现部分 `-z` 组合引入未解析 `memcmp`，未采用。保留等待与句柄同开时原有 PTY 的 `-z`，只在会话与它们同开时对匿名对象和配置使用 `-s`；重跑两档完整构建。
3. 扩展宿主夹具的第三档初次链接缺少 `os_x86_native_turn_v1`；新增仅在误入硬件门时终止测试的宿主断言，绝不模拟成功，重跑全部九组。生产源码未因夹具问题放宽前提。
4. 最终树介质交叉核对初次引用扩展夹具的旧目录，找不到父程序对照；改用本轮已通过的扩展夹具目录，三个内建 ELF 逐字节一致。

## 完整日志 SHA-256

| 环节 | 结论 | SHA-256 |
| --- | --- | --- |
| 旧补丁对 WAIT/IPC 基线 | 上下文冲突，已重基 | `f10018a6f75ceca8fc26f714914894c768f09e872f0a193314c20cf01251c59f` |
| 旧夹具首轮 | 组合档缺编译标志，已修正 | `dd7ec233c6e5685e534cf91d8770ea151b192463b31ce96966b6897078cb8e2e` |
| 修正夹具后 | 四组通过 | `d3758526b48777f5fa4d68696f7f8bd2abc1f08a90de9c6297e4e8671846a646` |
| 首轮组合 PE | 超限，已修正 | `8436bccc24c9d275ff0d7d544ea0fe3e28da6f485ce32e85c50a8c6aa2cb6dbf` |
| 首轮对象比较 | 不接受未解析的 memcmp | `a8a496987682abf0c6d913cfdaf53e6a81fd9fa62491c134106969c326804f22` |
| 分项比较 | 确认可用体积配置 | `39027e9b8e6ef41a6ffb13ec69bbef975517a5943b42cf1646b9d6713fe8e7ab` |
| 扩展夹具首轮 | 前六组通过，第三档缺硬件边界符号 | `a9313588786121d4de0bef1fb3057e3fb7ff31b80180eef3b7c7bd101f89f96a` |
| 已验证父子诊断的参照介质 | 读取基线构建摘要 | `64242d9195167b6201e732026948da6751f8ba56d895de4e1f58176205eb06bb` |
| 旧基线整合树关闭会话、保留诊断 | 通过 | `9f3f6d1661bd01e787c67f7b30ed0b38809aa715d1c963f66eab68caac7fd612` |
| 旧基线整合树诊断 PE 对照 | 代码段相同 | `baab922063c2dca34de144c39579418931bcba35d4fc8b57265a98e3b29a74c6` |
| 诊断 PE 差异定位 | 仅调试标识及嵌入校验值 | `00dda8dd624594f76b52672c029f0a6854d752fd7199c2d823f118368c6ed601` |
| 旧基线默认 PE | 通过 | `f63462c31ba4a4d5c2308ba49d0804740da7b5c05a6443203771b6de1a81b730` |
| 旧基线整合树默认 PE | 通过 | `2719afc9c2527e6484f571aa9057eaf7823c89e368f89ccc1a0252342ec46dcf` |
| 默认 PE 差异定位 | 仅调试标识及嵌入校验值 | `3c21236f641c63be577332143161a6dabe098a54fe054c2664ffd5c75fac1f51` |
| 最终生产入口静态复核 | 无登记或自动授权 | `87365784936f070797b4336dbbfb4ed583092c3812c6284b6134eee6f10b314f` |
| 主仓正式提交树核对 | 与最终受测树一致 | `01ddf5b79f87b17ad8d3d90539814c34c6d4b7abd65146a41969a50c4eadf3df` |
| 最终树首次交叉复核 | 夹具输出路径已修正 | `0ae1b7a4c217e6c3933e563fb4ef4dabb3c1b11ac3e02ce889defc45155da68e` |
| 前序整合：文档 | 通过 | `cee68ddf94c1315eeac2baad708f40a8a5e4e4352f802541b2d7c178690db70e` |
| 前序整合：原会话 | 通过 | `610868e96a1ef021c429123fba7c3f16084a5838797a1b620eb768931fc594ec` |
| 前序整合：扩展会话 | 通过 | `934ad6c07b522aad07901bbce9a15620ea8089c4bbbbbd1a7abddd610af91255` |
| 前序整合：通道 | 通过 | `f9cede3f598689f28df991385f9407edee6b05343d70ba161975fe4cd077eb06` |
| 前序整合：父子等待 | 通过 | `13d0f1b02a90a17e8c89f5eba4e5ad30675a6ba47df88ffa154ea60b1a117ccc` |
| 前序整合：会话配置 | 通过 | `cc98961e0dfb280f4adb87024df8be5f7ec577f93fcc0669b7044e2f06348f09` |
| 前序整合：父子配置 | 通过 | `775091bd130a95241078fbbab2f24320ce00852117224b96de084781936b37af` |
| 前序整合：联合配置 | 通过 | `5f501eb75f1794633ab29864587b696c1115d85526329555769af47328515d78` |
| 前序整合：维护构建 | 通过 | `d3284798a0d0a933387a5caa85999b1beaa9f316f42971d6c26661d701ed1b3b` |
| 前序整合：组合构建 | 通过 | `45463eb88ae29d60ca963161c7814fadf3bf37f90fcdfd20d6070d832bc9ae4e` |
| 前序整合：树与介质复核 | 通过 | `dde75938dce6f344b179a0aec109ceaffe19b53b77c2decc135a4ddaf044670a` |
| 最终基线重放 | 通过 | `c86e6056ceba8e58a66a870d0194eb62224d300c1bcc20d83a83bcdb355895e5` |
| 最终：文档 | 通过 | `cee68ddf94c1315eeac2baad708f40a8a5e4e4352f802541b2d7c178690db70e` |
| 最终：原会话 | 通过 | `f7f4aab0d649a529576e4756546de96d484b45cda062b93cfb7e67053a7c82ce` |
| 最终：扩展会话 | 通过 | `2e5076db3703763426f1a2bbb754623e89ec25d5a99df0c88e8f7f229566eb55` |
| 最终：通道 | 通过 | `b84aae26971127d22d7dc509925c649df2264bf8d838ee26ee41fdda8d55f4a6` |
| 最终：父子等待 | 通过 | `e866e5fec482b5561e4a61c86d7ee0444f62572d0df446ae349ede145c9a99ba` |
| 最终：会话配置 | 通过 | `a384410286e27e27ea4aa79bc89b9b3ed4669c73daddb2a9a787d6411106cad5` |
| 最终：父子配置 | 通过 | `ab44aa42d4e4dcf8cbadc258bb6e016267f4e5e6babd82fe3f175e7f703e51b4` |
| 最终：联合配置 | 通过 | `881d233a53a985cc6e05b95ff3b4640d021c8c824bd20bc1658b228d797a8e78` |
| 最终：维护构建 | 通过 | `87b1ab841682f9b829f94c860219a351c216ac3431eff3826decccb4cfb12494` |
| 最终：组合构建 | 通过 | `a8e7265c1186e9616b78e45b9c7cec3383c6b7751a8bf673e0209765bbee91cd` |
| 最终：树与介质复核 | 通过 | `405fa63bf7551762170e8aa050b7469d841ec635e290261181c158327147118b` |

宿主夹具文件摘要（在夹具目录按相对路径排序，以 `sha256sum` 的输出行再次计算 SHA-256）：`b917c62ca637c99e40c7ca43fb794a32c98ce8b9fee646ea3c090bbb2c618a5c`。

## 真实双固件维护环境回归

2026-12-26 14:03:52–14:04:30 UTC，隔离 QEMU q35/TCG 单核、SeaBIOS 和 OVMF，仅只读 Live ISO，无硬盘与网络。最终受测树 bf6abc87e72fd6f8e0b449fbd5acbb8d8ef5b817。仅启用 PROCESS_TASKS、NATIVE_CONTEXT、NATIVE_SESSIONS，未打开用户执行门和先行程序运行。验证 Live 冷启、version、ps、sched、双终端切换和 shutdown。无用户进程，sched 演示将回收计数 0→2，两种固件均正常退出。QMP 光盘读取分别 1,050,624 B 和 1,181,696 B，零写字节、写操作及 flush，前后 ISO SHA-256 一致。两张 PNG 只显示维护终端，不证明登录或普通账户凭据有效。

```text
EARLY: ELF mapped and released; not run
TTY: virtual consoles ready count=2
SCHED trace=ABABAB reclaimed=2 idle=1 ticks=2
SCHED demo PASS
```

| 全量记录 | SHA-256 |
| --- | --- |
| bios screen.png | `5a9f169c81311ce2eb4f046b293e0f6e90863f8e35add9c68978138a3ce1040a` |
| bios qmp.log | `a48cabcb13b42e49ab1e57f6e266f13dc8fd47d125f1a4aa8d7d123198e53173` |
| bios serial.log | `88edf886ad7bc7b11804f5c538714d494a7a2982f0e784d5f9d91898582815a3` |
| bios kernel.log | `7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81` |
| bios results.json | `491d158c3a2245d5d56e55ede73b6c3bd9dc6ea83a46dda2cba77bdcbd1417f7` |
| uefi screen.png | `a42c45a9e2673f476cb68b5c716bf29deb9fadf585c61f9be228c9befb4f4a77` |
| uefi qmp.log | `bced20a5cdcefec350caf7014d98f0a85072f1bdc1032881ff849e6f94f7dd12` |
| uefi serial.log | `1f5ddab3db757b5fe029ad049ddc48ef6eb87351b0597edbdf580936db8ff726` |
| uefi kernel.log | `f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb` |
| uefi results.json | `e98787ee39a200b888339f124faaa62a09fb84f35ce70d395884eab65d0ecce4` |
| native-session-run.log | `189553552e27e52e54797c07fd3be1821b426b03f826680f9af7b79c67aea1e0` |
| native-session-preflight.log | `625c94bdc93624d910da73b618e6cf088401928238aeb3bf4b7902abcb03e15a` |
| native-safe-smoke.py | `ac966cb16a90a0eef6841857412a20d5ee387b5bb156ddcb72066304c344c741` |

未进行实际认证、登录、用户态执行、写盘或持久数据验收。公开记录仅留关键摘录和摘要。
