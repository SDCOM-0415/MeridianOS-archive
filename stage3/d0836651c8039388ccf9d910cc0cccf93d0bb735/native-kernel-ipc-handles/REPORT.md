# 进程主任务的单次 IPC 方向委派与按值传输

2026-12-26 UTC。主仓提交 `d0836651c8039388ccf9d910cc0cccf93d0bb735`，基线 `7afe47bdd433f8effb572a7ed644ac8ee89f5c53`，精确候选树 `0b4af6c3eceda76e19523dd002cddbfcb5c7ce2f`。从 `5875f7d`、`05aee81` 开始试编，随后在 `e35527fc436ad25f66ebf30d877787b97ae81f3f` 上验证代码树 `c1ec0bf10869c41b62b213ff046770619429e436`，补充 design、roadmap 范围说明得到 `af8f4c5b1b259bdd0e37938949faf026c0a2932d`。重基后与该树相比仅有上游只读 Virtio 驱动、bringup 和 installed-root-handoff 三个文件变化；重新执行了最终树两档干净构建、宿主和配置轮换。

**范围：宿主内核回调、UEFI 对象和离线构建。** 没有来宾、硬件加速、真实磁盘、用户指令或截图。没有向时钟入口增加调用位；硬件门仍仅 INFO、PID、TICKS、EXIT。新增的 SEND、RECV、CLOSE 是可信内核按值接口，未接普通用户缓冲区、公开 SPAWN/WAIT、服务启动或标准流。这里的 256 个主任务不是 256 个用户程序，不计里程碑勾选。固件回归单独记录。

## 环境和命令

Linux x86-64 容器，Rust 1.85.1、GCC 14.2.0、Clang/LLD 19.1.7。预取的主仓固定工具提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 由 Makefile 校验。以代码树创建干净的本地测试快照，两个构建分别从独立检出运行：

```sh
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_HANDLES=1 all check iso usb
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_HANDLES=1 NATIVE_GATE=1 NATIVE_CLOCK_DIAG=1 all check iso usb
bash "$FIXTURE/config.sh" "$NEW_CONFIG_OUTPUT"
bash "$FIXTURE/run.sh" "$NEW_HOST_OUTPUT"
```

后两条在另一干净源码检出的根目录运行，FIXTURE 为本轮宿主测试夹具目录（夹具不另行公开），输出目录此前不存在。配置轮换有意复用相同的 build 以检查重建。没有外部部署、硬件指令或外来程序。

|配置|普通 PE（B）|Live PE（B）|距 1,031,680 B 上限|ISO（B）|USB（B）|
|---|---:|---:|---:|---:|---:|
|私有句柄|478720|1022976|8704|20269056|67108864|
|另开时钟硬件门、双进程时钟诊断|481792|1029120|2560|20281344|67108864|

两档均有 `Ran 23 tests ... OK` 和 `BUILD_PASS`，含 EFI、Legacy 镜像、受控测试盘和宿主检查。不增加容量，不停用任何默认模块。私有句柄档对同步代码和模块注册表采用 `-C opt-level=s`。

- 私有句柄 ISO / USB SHA256：`48c1e9e340b5b435f0704431dc08852234e309437ae91e33a31a288c7a6e248a` / `f15de60a801303717db482b0c77609e69c8873ead88553ad1879c8e39bf2492d`。
- 组合 ISO / USB SHA256：`953193affaf673ec9844bc21145c3b9031c724c6347d9760e2c4b50490b032cb` / `19c0635a881da306c17179335281f35b5c47e60d262c942ef4c1f8a11fab7a85`。

## 宿主结果

- `config.sh` 连续 7 次轮换 gate、句柄开关。同一构建目录中的 5 个私有入口按 0/5/0/0/5/0/5 出现；时钟入口按 0/0/0/1/1/1/0 出现，两个紧凑对象的哈希均随开关切换并可还原。缺依赖两档和参数不合法一档均按预期被拒。结果 `CONFIG_PASS`。
- `channel.c` 直接连接项目的 C 调度器和内存管理、Rust 进程账本、IPC、同步、ELF 校验、独占映射及原生启动块。宿主仅提供 ucontext 栈切换、对齐 RAM、计数时钟和设备胶水。ELF 只作为非活动数据。调度时钟切换计数不是 Ring 3 抢占。GCC -O2 + UBSan（仅 C）与 Clang -O2 各跑两档，基础 IPC 和带读写事件、发现、worker 支持及 TTY 预算的组合 IPC，均为 `CHANNEL_PASS`。
- `startup` 从自己的绑定映射读取实际启动头并比对本地表。`parent_run / child_run` 每轮同时运行两对主任务，分别转授单一待发放方向；全零表不继承。未交接时活动方返回 UNAVAILABLE，避免唯一可委派的线程等待自己。主任务栈暂不可分配时，一次初始开通和 12 次子发放回滚，后者用同一父方票据重新成功。没有发布失败子 PID。
- `sender / receiver / drive` 覆盖 1–64 B 完整消息、FIFO 深度 8、超过队列长度的连续写、按期检查已就绪、阻塞读写、双向取消、超时、重复关闭、关闭发送方后排空、撤接收方后清空和退出自动撤权。每组 7,417 条提交，7,313 条逐字节收到，104 条由关闭接收方清空；接收尾部及错误包清零。核心身份来自实际当前任务和同代映射，端点管理主体只管理生命周期，授权直接落到进程主体。内核调用方仍须受信，不等于验证了敌对输入、真实用户内存或服务发现。

```text
PASS open_rollback=1 channels=128 processes=256 startup=256 transfers=116 empty_children=12 rollbacks=12 messages=7417 received=7313 wiped=104 drains=103 peer_closed=25 exit_close=26
PASS grants=257 revoked=128 stale_close=230 full=129 empty=77 timeout=129 cancelled=26 blocked=1867 preempted=824 switches=4055 waits=256 frames=2959/2959 principals=398/398
```

## 失败、修正与原日志摘要

早期 UEFI 试编用 Rust 2021、`--crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=s --target x86_64-unknown-uefi -C no-redzone=yes`，加 `os_native_context`，分别切换 `os_native_gate`、`os_native_handles`。首次报 E0282（开通闭包返回类型未注明），补 `Result<Edge, u32>` 后通过。初次宿主基础档通过，扩展档因 C 侧缺少与 Rust 配对的 `OS_IPC_RECV_WORKER`，链接报 `undefined reference to os_scheduler_coop_worker_live_v1`；同步宏后重跑。首版组合构建 Live 1,036,800 B，超限 5,120 B，`PE exceeds the BIOS payload limit`；比较现有目标的 `-C opt-level=s/z` 后仅在句柄档对同步代码和模块注册表紧凑编译，组合重建通过。另调整待发放期间的自阻塞语义，重新验证已交接双方取消。README、bringup、decisions 的阶段及公开边界不变；检查 BUILD、design、native-handles、native-process-abi、roadmap 的 13 个新增或调整过的本地链接，复核全部路线图复选行无变化，`git diff --check` 通过。

|完整日志（仅保留 SHA256）|结论|SHA256|
|---|---|---|
|`00-objects.log`|初次对象编译失败，E0282|`964403962a857ea6937a1aabbf626b5524304a8a78f9a5571a5efcd8680a38db`|
|`01-objects.log`|四组合对象复验通过|`e5d96998ca49c362a261f6615152829fd6f4d1aece240e0f64277ef966d5f14d`|
|`02-host.log`|基础通过，扩展档链接缺宏|`2b6e90fd828ebb5270fef597e6c1affa3197bd2288705f6763710e6bcd636e99`|
|`03-host.log`|修复宏后四组通过|`9f29d8c82c2a142b75842cbeea953fb2c83ea1f4960082bdd817ecaea0d245eb`|
|`04-build-combined.log`|首版组合构建超限|`bbba7f238b07caab6071e1a6a60970939084bfd9dc6031c2a8043bc21a09048b`|
|`05-host.log`|调整未交接处理后四组通过|`8e2523e79b772b92f9d9ef30412dc50f4fb67537b994d383dfff58f33ac11765`|
|`06-sizing.log`|比较对象尺寸完成|`f90850ada3b7fc6779160c3c74ad1a1fd511f647cf118bf532d20169c3ebed43`|
|`07-build.log`|组合档干净构建通过|`8339c6696e6020fbcc604a76f828cdce42899cf8b3a1c567919d0749b2372be8`|
|`08-build.log`|私有句柄档干净构建通过|`95bcbdf57015434fffe7f12abfd94614810f6a61c394dcec8ae219fcfb2439df`|
|`09-config.log`|配置切换与依赖检查通过|`dbb564c9433935ed8e39e6be55438112884e42749fc61ee3fa2fa068329ebaa9`|
|`10-host.log`|干净快照四组宿主复验通过|`fcc142447272debd8a00255fe80c3831fc534b829f31b55d3cad496190d487a6`|
|`11-docs.log`|补丁、文档和复选项检查通过|`b1991a42d7987aa50b16a72bebb6ec9365b1d788f997a37242e683c3041ae4f2`|
|`12-rebase.log`|重基保留上游及文档检查通过|`307c92a98780d7c984c1be12d91f677cef63759a6fb7afef4e0c87052dd745c5`|
|`13-build.log`|重基后私有句柄干净构建通过|`aaf2f0d6a9fc226ffda0519a8b5a4430811bb4b3054cbe08e47c704cc88146f6`|
|`14-build.log`|重基后组合档干净构建通过|`f67149a204406d34a16c8504cfa2c96c5c26d8529f3ed5586e54ae51c9cc233a`|
|`15-host.log`|重基后四组宿主复验通过|`4668a9c421f1e7c822cec806c0281f0fd24d7c029c7ea60fd033a9e444955dd5`|
|`16-config.log`|重基后配置切换和依赖复验通过|`1359cc94315d78241bf9b4b9f8ef7812ae354bca9254486db1757562678e8096`|

## 最终主仓重基与真实双固件维护回归

原先完成宿主验证后，主仓已先合入 D-029 离线系统清单。随后在新基线 `a747dd1208016b0ed10134bfa1bc2bd9089eeb9e` 上原样应用三份补丁，最终源码树为 `cd19ad36c6c81a892a53566672171da65aba161b`。重新以本报告的第一条构建命令执行 `all check iso usb`，均通过。最终普通 PE、Live PE、ISO、USB 均与上述私有句柄构建逐字节相同；组合档的单独构建结果仍对应原候选树。验证了 `docs/roadmap.md` 的复选行无变化。

2026-12-26 13:17:27–13:17:37 UTC 在隔离的 QEMU TCG 单核 q35 窗口分别使用 SeaBIOS 和 OVMF 冷启动私有句柄 ISO。未启用时钟入口，镜像以只读光盘连接，无硬盘、无联网；固件变量只用隔离临时副本。通过 QMP 核对只读标志、块统计、PNG 截屏和退出；运行维护 TTY `version`、`ps`、`sched`、Alt+F2 后 `echo VT2`、Alt+F1、`shutdown`。运行前后 ISO SHA-256 相同；两组写字节、写操作及 flush 均为零。SeaBIOS 读取 1,050,624 B、由 ACPI S5 停止；OVMF 读取 1,181,696 B、由 UEFI ResetSystem 停止。两组宿主 QEMU 返回 0。两张 PNG 仅反映各固件的维护终端，不证明普通用户进程通信，截图用于私下交付，公开记录仅留哈希。

```text
EARLY: ELF mapped and released; not run
TTY: virtual consoles ready count=2
SCHED trace=ABABAB reclaimed=2 idle=1 ticks=2
SCHED demo PASS
Power: ACPI S5
Power: UEFI ResetSystem shutdown
```

| 全量文件 | SHA-256 |
| --- | --- |
| 最终重基 18-build.log | `205e5929ab1f13fdadfa88b004960f6f64d78ffd1c6cf84b5bdc051e7d1d9a6a` |
| 最终重基 19-compare.log | `1f293fb80f9ee018f71d3028c6466c7f89d6ad5d52cf4010a23930282cabc883` |
| bios serial.log | `8a1c63391efa6e56d3e9e3f84c96fd359a212f66ec94735557001e3c544cbe52` |
| bios kernel.log | `7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81` |
| bios qmp.log | `bb921078b7a11103dbc5d057f1f977f9edcd40a3864a4c1740bd5c66cc51a792` |
| bios screen.png | `23a7b280fe2a0632b90c411c9ba185380034d97c919ce66e1d1a0a4f244bd5dc` |
| bios results.json | `eb3a2bd077a8cc78959506654027de924d6d5d758674a3cd133f21f15a28353a` |
| uefi serial.log | `8001c036ad646ce37ff11500448ca907a26eac224649fcc517293c4ed326fe99` |
| uefi kernel.log | `f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb` |
| uefi qmp.log | `8248cc492d96cb3eb90e5a30922885c840cd6979878912ea149c3d4ba1f92b52` |
| uefi screen.png | `28a0dd9b8c707d3a8a2c28040543daee6f32ff100cf2e5773d8d92579ec10b46` |
| uefi results.json | `8b24f0a6f084387a0c194bf34f76cec7d122c269702b0f93411e146705eea56d` |
| native-handles-run.log | `49ec8a751000f581b729adc2c2c5d6833c909633b04e2f881be45d169a55520c` |
| native-safe-smoke.py | `ac966cb16a90a0eef6841857412a20d5ee387b5bb156ddcb72066304c344c741` |

**未验证：** 任何普通用户态 SEND/RECV/CLOSE、通过普通父进程收取退出、实际只读根卷切换、服务或登录。
