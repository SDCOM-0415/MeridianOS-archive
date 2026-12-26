# 普通会话的固定前台程序与阻塞等待：宿主复核

2026-12-26 UTC（北京时间 12 月 27 日），主仓 `919a3af4d217179c3cc4b4a83da54792b3873a57`，直接基线树 `01776d0e668c420482e6a4d0abab5aae1e31cf8b`（含已就绪存储服务停止分支），验证树 `572a8ebd346ec5b37da9ad4989936eead1204eae`。27 份改动用独立索引重放，各 Git 对象及 `git diff --check` 通过。补丁 SHA-256 `7de22763b5bf513e977ef6d98e020762a4b84a8ff426f379c9c8b41f6bd1dbbb`。

**仅宿主。** Linux x86-64 隔离容器，Debian 13，GCC 14.2.0 + UBSan、Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、e2fsprogs 1.47.2、sfdisk 2.41.5、Python 3.13.5。无联网、真实盘、虚拟机加速或 QEMU 实例，故没有来宾截图。固件名称只出现在构建工具的单元测试中。未证明真实 CPL3 程序、PIT 中断、登录或 HOME 跨重启写入，不勾选路线图。

## 行为与依赖

默认 `INSTALLED_COMMAND=0`，不改变维护终端或 Live。显式部署需要同档核验的 `mrdsh`、额外固定的 `/bin/mrdargs` 和已兑换且准许子项的普通会话。必须先由受信登录提供方通过 `os_process_login_source_v1` 登记，逐轮核验原身份、服务、终端及卷代次，授予 `OS_SESSION_CHILDREN_V1`；本批不提供签发者。路径和参数不是权限。程序仅继承重新发放的只写标准输出，不获得任意 IPC、输入、文件或再委派权限。脚本没有向系统增加测试用户或签发者。

- 普通会话宿主流程用人工内存输入、受控上游提供方和用户 CPU 转场替身。读取真实的 ELF、ext4 与 VFS，核对 PT_LOAD、启动块和初始帧；调度、进程账本、普通 PTY、IPC FIFO、凭据处理库及用户程序 C 逻辑由宿主运行。每个 A/B 介质都是 64 MiB 人工稀疏文件，每卷 8 MiB，`e2fsck -fn` 和 `sfdisk --verify` 通过；A 的 HOME 位于 ROOT，B 为同一盘上的独立卷，**不是两台块设备**。
- 两编译器 × A/B × 80 例，320/320。每组 44 个场景和 36 个单字段条件，405 次前台专项核对，发布 16 个子项、14 个进入模拟用户回合，前台收取 12 份结果；其他涉及父先退、失权与孤儿接管。每组共回收 358 个任务，期末资源核对通过，盘写入为零。`WAIT_CANCEL` 每组两次取消后收回同一子项，父子分处 WAIT 和 PTY 堵塞时分别验证挂断及撤权。`LARGE` 用 4096 B 启动块直接调用，核对 4084 B 输出及一次 mountd 停止交付，不算 Shell 输入长度。
- 交互样例 `ONE=alpha` 后运行 `mrdargs $ONE 'two words' ''`，逐字核对 `alpha\ntwo words\n\n`；`/bin/mrdargs omega` 输出 `omega\n`。未委派或未知命令显示 `mrdsh: no program grant`。独立 `mrdargs` 核心 542/542（含 1–256 B 短写、64 个参数、空行及 UTF-8）。严格封装 48/48（通过 4、拒绝 44）；额外程序缺失、内容、模式、所有者或父目录不符，20/20 在发布前拒绝，无 init。
- **调度专项 16/16。** 在合法的内核栈、单层保护和模拟硬件返回边界调用实际 `os_scheduler_native_tick_v1`。每个子项分别模拟 4、5、8 或 17 次定时器返回。32 次父方未来绝对期限 WAIT 均先进入 PARKED，到期后再在同一 PID 上无限期阻塞，最后正常收取一次。272 次模拟 tick 后原内存帧逐字节不变，实际宿主调度向其他栈切出 128 次；没有将 IRQ 保存、还原或寄存器硬件隔离列作已测。单独的四 tick 预跑不重复计数。
- **退出专项 12/12。** 用直接 ABI 调用和约定的 HAL 状态返回，逐例确认父方先阻塞、脱栈后只收取一次、重复等待报告 CHILD。正常 EXIT 保留完整 `0xffffffff`；模拟故障及停止执行条件分别交付原因 2、3，低位均为零。没有执行故障指令或冒充真实 CPU。
- 干净默认 `all check` 通过 surface、boot-map、tty、console、shell 及 23 个 Python 用例；EFI 476160 B、BIOS 原始映像 1048576 B。普通命令档部署模板 648192 B；额外启用授权、登录文件、受保护终端及预先指定的 q35 PS/2 构建为 693760 B（仅链接，没有签发者）。同目录切回基础档 630784 B，再开普通命令档，与独立首次构建逐字节相同。4 个无效开关组合均被拒绝。

## 命令与关键段

固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。在独立源码和空构建目录运行；`D` 为临时用例，`W` 为私有输出。按部署手册预置人工 q35 目标，未接设备。测试夹具不随精简证据发布。

```bash
common=(-j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328)
profile=(PROCESS_TASKS=1 SERVICE_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1)
make "${common[@]}" all check
make "${common[@]}" "${profile[@]}" INSTALLED_COMMAND=1 native-mrdsh installed-root-programs live-resources
bash "$D/control.sh" "$W/unit"; bash "$D/args.sh" "$W/unit"
python3 "$D/fixture.py" . "$W/vol"; python3 "$D/package.py" . "$W/vol"
bash "$D/build.sh" "$W/out" "$PWD/build"; bash "$D/run.sh" "$W/out" "$W/vol"
python3 "$D/volume.py" . "$W/out"
bash "$D/tick/build.sh" "$W/out"; (cd "$W"; bash tick/test.sh)
bash "$D/results/build.sh" "$W/out"; (cd "$W"; bash results/test.sh)
make "${common[@]}" "${profile[@]}" INSTALLED_COMMAND=1 INSTALLED_AUTHORITY=1 PROTECTED_CONSOLE=1 INSTALLED_PS2=1 INSTALLED_LOGIN_FILES=1 installed-root-base
make "${common[@]}" "${profile[@]}" INSTALLED_COMMAND=0 installed-root-base
make "${common[@]}" "${profile[@]}" INSTALLED_COMMAND=1 installed-root-base
```

```text
COMMAND case=OK activated=2 published=2 waited=2 writes=7 checks=53 closed=1 cancellations=0
COMMAND case=WAIT_CANCEL activated=2 published=2 waited=2 writes=7 checks=53 closed=1 cancellations=2
COMMAND case=ORPHAN activated=0 published=1 waited=0 writes=0 checks=12 closed=0 cancellations=0
PTY both parked, release=HANGUP_BUSY completed
STOP dedicated channel delivery: mountd=1 deviced=0
TIMER-MODEL base=17 expiry=2 parked-again=2 ticks=34 resumes=34 descheduled=16 exits=2
WAIT-MODEL reason=1 status=4294967295 detached=1 consumed-once=1
WAIT-MODEL reason=2 status=0 detached=1 consumed-once=1
WAIT-MODEL reason=3 status=0 detached=1 consumed-once=1
```

## SHA-256

```text
26f12602208084de7a02d5f9c287434b7609fb9a3c3c50d6b813b969a8bdbd65  build/native-mrdsh-command/mrdsh  (16384 B)
4b1c134fa32caf00cf6a4a9e70930ca5057f26245c5e70da4b9d29bc6a520664  build/native-mrdargs/mrdargs  (5714 B)
f022b7894a4672272da9f01c6e110c66d743f08e874e25aebd275edca5f10ecb  build/installed-root/kernel.base  (648192 B)
f5e6132d86a52802d7174cd3f2027ae62c448ddc549727d6947f14025864aeca  A/medium.img (before = after)
ffb68959a39e1ba2ef62b5c7706e32cd74476215cb81359ef0c8568e8e28f5a1  B/medium.img (before = after)
```

下列完整日志仅存名称、结论及 SHA-256；不含原始日志、脚本、可执行文件或验证包。

```text
d1730b408b1ca650c5a3120e8d4ba600a46c4e8491ec19348d21c034c63100d7  PASS  args
745879f300ffcd78369e2d23629a2d818b1eebb91c251c8b3bc7670aaaff12f2  PASS  both-default
889257e2d2ce62c465b866f32447b00fde64d87faa866b87be430856d5dd3b01  PASS  both-default-sizes
c28913890ca2b070d10e7af94c202af884cd95308b6c4c16c3724fd63ae3a9c5  PASS  build-current
b9690ddd36f4aa1e08bd5920c14d0ba005922a589600c90e713da36b3f37b7b8  PASS  control
c9283101f86543fc90195873474397151cbd9c7c9e6dcd11afc1520f7a59588d  PASS  extra
d7204a5b1d39f559abaa716518cf6498f9e278376040a223e24250bd566630ca  PASS  extra-build
86b666134432658716321f2c5435128922471a3dedf586df164a9be9da6a478a  PASS  extra-plain
27fba8432ba14e8376756b761388c85677c997fd9b130e8d3b738eb37fb959cb  PASS  extra-restored
eecb1e2f5fe71831b058e27753f48f3fe76d3be6fe0c514bd2b2958d4a1ce979  PASS  fixture
f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d  PASS  host
db3ab1b3d19c57d2e3454c990b593771b859dd1add6e74f8098df5cc5cccb2f9  PASS  package
eb03968910920c2bb7f73cb2b34137b9e0640f2f757076e57800511998725864  PASS  results
f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d  PASS  results-build
245d784cc36513d978638402dd4c25c97b8b9f9f118be42693f7c7c15e0e222b  PASS  run
3b67f4283dd8fdf8d6f1e8b081036b85db483cdf9e1ce1469c977e4982bfdb43  PASS  tick
f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d  PASS  tick-build
7a21f9d08a8d94a24651f9aba0374680f68dc9a5973332d981c8155b254e2591  PASS  tick-pilot
d264a22770d1333783b230a1ad80dcb2a08dc364527c92bab75bf5966e37b002  PASS  volume
```
