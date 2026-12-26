# 原生进程 v1：非活动用户栈、初始现场与私有值分派

2026-12-26，主仓提交 `60094a361ad35befdc901d8b92010edbc0cbffa1`。最终基线 `7110abc94d4dc0076cec9254529b6e50b73cb204`，候选树 `5b88eb3f010b1d801d485af448fa19d1fcafdbb8`。Linux x86-64 容器，GCC 14.2、Clang/LLD 19.1.7、Rust 1.85.1。工具快照 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，使用固定哈希校验的预取缓存。

**本记录只覆盖宿主测试和构建。** 不运行来宾、用户指令或特权切换，不接真实磁盘，无虚拟化加速、无截图。启动回归须另记。普通进程硬件入口、活动映射切换、用户态抢占、用户进程通信、等待及权限隔离未验收。

## 最终候选

- 在没有既有构建产物的独立检出执行 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 all check iso usb`。包括 EFI、Legacy BIOS 镜像、受控测试盘、5 个宿主测试程序与 Python 23 项，`Ran 23 tests … OK`，`BUILD_PASS`。普通 PE 481792 B、Live PE 1029120 B，距 1031680 B 上限 2560 B。ISO 20281344 B、USB 67108864 B，SHA-256 分别为 `9676d13bafe59d06293aec8e09ca489d563db53dd8365a9219c5af55cbd1a84e`、`5f0aaa0f8ec80d5d4a83bda780a48c32dd8b782a6eb31104a0641b1d703cbd60`。未上传镜像。
- 宿主矩阵：`bash "$FIXTURE/run.sh" "$NEW_OUTPUT"`。GCC -O2 + UBSan 和 Clang -O2，分别组合 `SERVICE_TASKS=0/1` 和 `SCHED_TTY_BUDGET=0/1`，8 组全通过。仅 GCC 编译的 C 部分带 UBSan。使用项目调度器、内存和映射管理器、ELF 校验、进程账本、IPC 身份、SDK 参数打包与编解码；替代硬件部分为对齐内存、ucontext、计数时钟。固定两段 ELF 只作为数据输入。夹具通过链接器包装观察非活动映射的分块写入；使用原读取接口逐字节核对。未把映射句柄交给生产调用者。
- 每组 `PASS staged=259 private_exit=258 continuation_return=1 preempted_callbacks=257 blocked_parent=1 retry_exit=1`。检查 11–4096 B 的代表长度、64 参数和 64 环境项、四份并存映射、栈顶对齐与补零、全部初始通用寄存器和 512 B 干净浮点初值，2441 次分块读回。INFO=15、PID 取本任务、TICKS 含饱和值；正确形状的其余七项均不可用，错误返回值为零。核对 0 和 UINT32_MAX 等退出码、普通内核回调返回与私有 EXIT 不混淆、父任务阻塞、脱栈回收和清理重试。17 个分块位置逐一模拟未能写入，另测无启动块、栈分配失败，19 次整笔回滚均不发布子项。
- 每组无服务桥时 3344 个任务、37147 个帧、3398 个 IPC 身份全部归还；开启服务桥时同时回归 142 个计划，3878 个任务、43021 个帧、3933 个身份全部归还。控制台、普通回调、服务任务、嵌套保护及映射查询不可用时不能使用私有分派。以上抢占、退出、等待全部是**可信内核任务**，不是用户进程。
- `rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C no-vectorize-loops -C no-vectorize-slp -C no-redzone=yes -C opt-level=<2|z> --target <target> src/kernel/native_abi.rs` 独立编译 Linux、UEFI、none 三目标。GCC ASan+UBSan 与 Clang -Oz 合约回归各 `PASS plans=8241 replies=284639 entries=8249 unchanged-failures=4134`。另建 `make sdk sdk-dist sdk-sysroot sdk-lines`、`make native-shell`，通过四份 C 头与三份 Rust 定义逐字节比较和 Shell 可重定位链接。核对规范 18 个链接、11 个调用和 17 个状态。
- `make -n` 对缺少 PROCESS_TASKS、NATIVE_CONTEXT=2、关闭 EARLY_ELF 或 IPC_ENDPOINTS 四个无效组合按预期拒绝。用同一输出目录反复编译 process.rs、user_space.rs、scheduler.c，NATIVE_CONTEXT=0→1→0→1，符号检查符合配置。独立 `make PROCESS_TASKS=1 NATIVE_CONTEXT=1 installed-root-tool` 构建通过；`installed-root-base` 仅检查 make -n 的模板链接命令。未封装、部署或启动根卷。
- 同步 Shell 与离线 PE 变更前，基线 `747c36b4f16c977ae4e29727275c12676ab3a3f3` 的树 `e14bff3932ff344e7784671ef6f44bba696a0d44` 以同样参数分别新检出执行 all/check/iso/usb。默认、仅 PROCESS_TASKS、另开 SERVICE_TASKS、另开 NATIVE_CONTEXT、两项同开均通过，Live PE 依次为 1019392、1025024、1025024、1029120、1028096 B。最终树对 NATIVE_CONTEXT 主配置重建，ISO/USB 均与重基前同哈希；其余四档不冒称在最终树重跑。

## 迭代中发现和修正

1. 首版 Live PE 1032192 B，超出上限 512 B，`bios_image.py: error: PE exceeds the BIOS payload limit (1031680 bytes)`。比较 s、z 目标对象，user_space 的 z 对象还引用未提供的 panic，未采用。只在启用 NATIVE_CONTEXT 时对该单元采用 s 优化，不改上限、不删功能。原生和合并配置重建通过。
2. 首轮无服务桥四组通过，服务桥夹具编译发生 `conflicting types for 'launch'`，改为独立夹具名。下一轮把共享复制类型模块设为私有导致 `struct Read is never constructed`，宿主及目标编译均失败；恢复共享类型模块的 Rust 可见性，不改 C 接口或抑制警告。修正后八组通过，增加完整操作表与服务上下文检查后再次通过。

## 全量日志 SHA-256

只保留关键结果和指纹，不入仓完整日志或生成物。

| 项目 | SHA-256 |
| --- | --- |
| 最终主配置构建 | `9da283ad14736aa4443dec0e97f6ce9131e557118a455da0028a0baf69a6a058` |
| 最终 8 组宿主矩阵 | `50eb477f8051631b3631f404e344dcf252ec64b762cf153abcb9fe92ab709489` |
| 最终 ABI、SDK、Shell、文档及依赖 | `57fbc8ca6a98c3f183eb4de2790d7501e0ca17a557f79390c73315a7bc551210` |
| 最终开关切换与离线工具 | `bad471ebfa95ca8282bab03a00581acf590e62308c8a0fe11e83a586e6f3fadc` |
| 重基前默认 | `6207b1bb7a2f6d560fa1b930ae6c20f38b3e9b5b44d2743257d1a34ccf5d7ed5` |
| 重基前私有任务 | `73ebd9ece8168c6e02639770ec9e9650cb190f6966bfc84ad004e8865651c0b0` |
| 重基前服务桥 | `a95e74e15f5c660ff495e0bb71bea8175dd0c923bba1a22681d9784a2a5c4d39` |
| 重基前原生上下文 | `90a98543957fc36f46a44c97ee19acd03aedee5675a064da85937dcec24a76ad` |
| 重基前服务桥与原生上下文 | `4dc170c3e7b991fb7f3bc1378ae80b44c7a0f969e902fdde0692b50f5a1b5923` |
| 重基前扩充宿主矩阵 | `ec8a5c7ff3a3c0a061662f7e482333eaa20dee7bcadf440d32ed46635c4dadfa` |
| 早期宿主矩阵通过 | `eb1da65d278df4f66292bbb6471cbdb6f9b34b1bdceb023a3f53f6faedab82d8` |
| 早期目标对象编译 | `efe688419dceeea0d695a0207812c67d45f84ffba5512b91ece53e664ab2c0d8` |
| 首版 Live 超限（失败） | `786c2a07099533ed9f93f7233cae9c6bb36f82317711ca22b633237606f64ee2` |
| 目标对象体积及符号比较 | `a0958e7f7ed25c016b489fadf46f6a75378a9cdf39467ba486a09dfe3f803062` |
| 夹具函数名冲突（失败） | `deb275b547c783412113e88eca5c2d0b578450eb260b85208c59676cd9a97f67` |
| 共享类型可见性宿主编译（失败） | `4ace6f602fb735e3abee325734c750560167c22c779c9285d70e13a44e61530a` |
| 共享类型可见性目标编译（失败） | `367e98ce18b1644931379e0159eae8502f8f2f822844c205e508f928df5d5922` |

## 整合双固件回归

精确树 5b88eb3f010b1d801d485af448fa19d1fcafdbb8；2026-12-26 UTC，QEMU q35 TCG、单核 256 MiB、无网络，无硬盘。逐台独占启动只读 Live ISO，显式 PROCESS_TASKS=1 NATIVE_CONTEXT=1，EARLY_RUN=0。OVMF 使用一次性变量副本。
只回归 SeaBIOS/OVMF 冷启动、维护 TTY、version、ps、sched、ps、Alt+F2/F1、shutdown；未创建普通用户进程，没有执行用户态指令。
全量编排日志 SHA256：60b71e2bb219377e6523cf7964aada4c7238e92999e1ce282fbcb4d35fa94209

### bios

2026-12-26T12:11:22.830521+00:00 → 2026-12-26T12:11:25.645085+00:00，退出码 0。ISO SHA256 9676d13bafe59d06293aec8e09ca489d563db53dd8365a9219c5af55cbd1a84e；实际 PNG SHA256 c86160291c4e122cf4346fcb126472f4d813e074beca82db61c3f6c235ea0aa7，截图不公开。
块统计：{'rd_bytes': 1056768, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0} → {'rd_bytes': 1056768, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}。
- serial.log SHA256: 3e8ae9b52525daaf1e305842702d41daf3cd7ab3fc8d7493a0d0e4c1cb0ff808
- kernel.log SHA256: 7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81
- qmp.log SHA256: 531c2b12e3cec04f3834621d8400cc3804193675e2cf4e26dc705966ed1a4d60
- stderr.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

```text
TTY: virtual consoles ready count=2
Power: ACPI S5 PM1a=0x0000000000000604 PM1b=0x0000000000000000
EARLY: ELF mapped and released; not run
SCHED cooperative reclaimed=0
SCHED trace=ABABAB reclaimed=2 idle=1 ticks=2
SCHED demo PASS
SCHED cooperative reclaimed=2
Shutting down...
```

### uefi

2026-12-26T12:11:25.651561+00:00 → 2026-12-26T12:11:36.143710+00:00，退出码 0。ISO SHA256 9676d13bafe59d06293aec8e09ca489d563db53dd8365a9219c5af55cbd1a84e；实际 PNG SHA256 9b0e467bcb17afc733cf4b16afd797506786617d0a01414317819a6adb9a7dd2，截图不公开。
块统计：{'rd_bytes': 1181696, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0} → {'rd_bytes': 1181696, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}。
- serial.log SHA256: 83bbb547a1e0b2b4e155e7a0a7ef8dfd6dbdf671c544d825fd9641baac528169
- kernel.log SHA256: f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb
- qmp.log SHA256: f469c9f95f7d5198e6abb301c12711d77f01f9e686eb0abcbc855fb33463771b
- stderr.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

```text
TTY: virtual consoles ready count=2
Power: UEFI ResetSystem shutdown
EARLY: ELF mapped and released; not run
SCHED cooperative reclaimed=0
SCHED trace=ABABAB reclaimed=2 idle=1 ticks=2
SCHED demo PASS
SCHED cooperative reclaimed=2
Shutting down...
```
