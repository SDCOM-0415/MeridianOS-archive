# 固定服务子任务：v2 宿主联测

2026-12-26（UTC），Linux x86-64 隔离容器，Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2.0。只读普通文件，未接入真实设备。本报告不含 QEMU、固件、特权指令或目标 ELF 执行；无图形画面，截图 0 张。主仓完整提交以上级归档主报告及其目录为准。这里单列组合前的基线、受测树和构建边界。

- 主仓基线 `e04072e929dc23b5abfca810cc4f4d28fba2c216`，含首任务增量的父树 `c5cbb121db4db4532594033d23d155db1ba18395`。
- 子任务 v2 独立树 `bd4e51ca33ae38550e7b5e13915d10ed05e5c325`，增量 SHA-256 `b845e9a23b9b36953d7f497b1fa5295e14f430a680f92eebb6045cadc727c7c8`。独立索引回放并核对 tree。独立树介质输入仍为前一组配对的静态 ELF，**不**代表已把新版存储程序部署到该组介质。
- 宿主将新存储运行库的 C 源码（独立增量 SHA-256 `092e26aed3a1925e0c5f76c7f416f7ac04e24bd984209b3b40fff47ac9ff38e3`）编译为普通宿主代码。绑定与采样分开，未从介质执行任何字节。

## 验证范围

实际运行内核 GPT/ext4 只读访问、VFS、五角色配对、ELF 规划、映射与复制、线程调度器、父子账本、D-028 编解码、存储代理和 IPC FIFO。HAL 由 ucontext 和人工内存代替，真实 init、mountd、deviced **C 控制逻辑**在宿主独立栈上驱动模拟陷入。授权来源、上级控制端、登录控制对端均为宿主夹具。入口参数、父子关系、页帧映像和局部索引经核对；真实部署目录不安装这些替身。

- A 为 ROOT 内的 HOME，B 为独立 HOME。每个编译器、每个布局 63 组（21 个有名场景＋42 个授权反例）；GCC 对宿主 C 启用 UBSan，Clang 独立构建。v2 正式矩阵 252/252 通过，A/B 介质前后 SHA-256 均一致。
- 正向一次：真实分配 3 个子任务；两份 160 B 的只读绑定各交付一次，再分别交付 184 B 和 120 B 新观察。上级收到一次通知，逆序发停、收取实际退出各 3 次，18 条附加拒绝断言，92 次模拟回合。退出后验证全部 256 个测试帧、工作栈和 16 个 IPC 主体可再分配，没有遗留父子记录。
- 反向：缺少子项授权者、栈分配失败、程序顺序/参数/方向不符，以及 42 种身份、对象、代次、摘要和局部索引错误，均未发布错误角色。缺失设备或登录提供方时，已启动项逆序停止和收取，不报告上级就绪。另测错误写回跨度、首次读超时、介质读取期间截止、角色撤销、介质失效、父任务先退及孤儿回收。独立 Shell 只读借用仅比较数据及代次，不代表获得会话权限。
- 这不是普通用户登录、真实系统服务运行或路线图勾选的证据。无生产来源时必须拒绝；实际来宾结果另见独立报告。

## 构建与复现

从两份独立的干净受测源码分别编译，保持 `BUILD=build`。使用项目要求的两个目标工具链及已校验工具输入，`RUSTC` 指向匹配目标的工具链入口。下列第二次构建另加 `NATIVE_HANDLES=1 NATIVE_SESSIONS=1 NATIVE_STREAMS=1 PTY_PAIRS=1`，其作用范围是部署 PE 联编，不代表执行了 PTY 会话。

```sh
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
     PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 EXT4_PROBE=1 \
     installed-root-programs live-resources installed-root-base
```

`T` 为受控宿主测试目录（夹具不随本报告公开），`D` 为新建的外部临时目录，`F` 为首任务同批人工 A/B 普通文件夹具根目录，`S` 为配套新版存储服务源目录。使用同批配对的构建输出，不混用其他代次。宿主工具仅接受已核对的人工输入。

```sh
sha256sum "$F"/{A,B}/medium.img
PROGRAMS="$PWD/build" RUNTIME="$S" bash "$T/host/build.sh" "$D/obj"
bash "$T/host/test.sh" "$D/obj" "$F"
sha256sum "$F"/{A,B}/medium.img
```

## 关键结果及全量日志 SHA-256

- 基础档独立完整构建通过，部署 PE 620032 B，SHA-256 `30cd6b4ad1eab6222842550c416285a76def05cbd789fc74676b70b9f2b6150f`。构建日志 `f13773fc3e205881722aefe727c1a6114d1ab748746fdef1e1c6d494ae0ebf4f`。
- 标准流档独立完整构建通过，部署 PE 623104 B，SHA-256 `9c4e4d25272ff1164ebf02735c91d1c85ded98b16713a1c3e91370b53faca017`。构建日志 `33103f5a75c600b9dea74f9ca4cad1a0131a43427953c2ce4db2e056ead8b480`。
- 独立夹具 A `78d3d97644da9fb4f0f35c4d35643a79bd5265c787ce978c0460493f8f90c513`，B `ece829fb6a8099000911ee9bafd4c7cec6106954c24db443f7636a725aabcd33`。宿主构建日志 `f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d`，宿主测试日志 `d5feb0c94ad0ae597fbab0753611cf5e31c68906ffc974f16ad29434cc5372bf`。

```text
HOST layout=A case=OK bad=0 tries=3 committed=3 undo=0 retired=3 bind=1/1 sample=1/1 ready=1/1/1 init_up=1 stop=1/1/1 waits=3 negatives=18 parent=257/0 turns=92 resources=clean
HOST layout=A case=NO_LOGIN bad=0 tries=3 committed=2 undo=1 retired=2 bind=1/1 sample=1/1 ready=1/1/0 init_up=0 stop=1/1/0 waits=2 negatives=0 parent=257/8 turns=56 resources=clean
HOST layout=A case=ORPHAN bad=0 tries=2 committed=2 undo=0 retired=2 bind=1/1 sample=1/0 ready=1/0/0 init_up=0 stop=0/0/0 waits=0 negatives=0 parent=258/0 turns=30 resources=clean
HOST layout=A case=BIND_MID bad=0 tries=1 committed=1 undo=0 retired=1 bind=0/0 sample=0/0 ready=0/0/0 init_up=0 stop=0/0/0 waits=1 negatives=0 parent=257/9 turns=19 resources=clean
HOST layout=A case=BAD bad=42 tries=1 committed=0 undo=1 retired=0 bind=0/0 sample=0/0 ready=0/0/0 init_up=0 stop=0/0/0 waits=0 negatives=0 parent=257/8 turns=10 resources=clean
```

## 失败记录

- 早期宿主链接发现可变索引保留 `panic_bounds_check`；继承项改用有界查询。初期宿主包装同名源引入导致重复定义，包装文件改为独立名称（失败日志 `860ed316b36ef1736efb55371e19e41732b08d778e4e266ce81c8329db797467`）。这些开发期失败均不计入正式回归。
- v1 的宿主通过不能证明目标能链接。标准流档 Rust 首先报告 `os_ipc_send_v1`、`os_ipc_receive_v1` 的重复异型声明（日志 `e6d2b4de3a7de1121740ec39bf653472f8f8a7f8b6c9033c6f3f1bb572857f00`）；改为直接复用既有类型和声明。独立重链又报告 `copy_from_slice::len_mismatch_fail` 未定义（日志 `639c53f489d83f0ce4e797b1ec87bec836eff661bee371afc51f8b9d7949684e`）；改用定长迭代及常量复制。未放松警告、未增加宿主错误处理存根。复现构建曾因自定义输出目录违反 `REPRODUCIBLE=1` 而被 Makefile 拒绝，随后两档均从空的默认输出目录重建。

