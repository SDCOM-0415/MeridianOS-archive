# 3A 受保护终端一次保管：宿主串测与 COFF 试链

2026-12-31，主仓提交 `683c99c28e9e6954e9beca81d935dd9049b8a77a`；基线 `edd904d2c2f8b68a316e35a4fb3627913348eb39`。本轮复核候选树 `eeb754b69a9c769e191663d414c250e6d38bbb76`，保管代码 SHA-256 `cbf59b548c5376b2857924966274ac4f28cb0b7aed3833388498e89c457d4c80`。

- 容器 Debian 13.7，Linux 6.18.64 x86-64，rustc 1.85.1，GNU Make 4.4.1、GCC 14.2、Clang/LLD 19.1.7，Python 3.13.5。沿用主仓 `TOOLS_COMMIT=f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，未改工具。无实体键盘、账户、密钥或部署介质；未运行 QEMU/KVM、真机或 CI，无来宾截图。
- 只验证未默认启用的内核保管库。受保护设备、调度、时钟、VFS 内容、核准源、核验线程和工作交接均为宿主夹具；不注册生产凭据、发普通会话、启动服务或替代启用审批。真实就绪、独立核验线程栈余量、硬件熵源、登录、双固件 ROOT 首读及跨重启均未验收。

## 复跑方法

在主仓根运行。用同目录的独立脚本作 `suite`，临时输出放树外的独占目录 `out`；`RUSTC` 支持同版 UEFI 和 x86_64-unknown-none 目标。

```sh
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 \
  NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 INSTALLED_AUTHORITY=1 \
  INSTALLED_LOGIN_FILES=1 INSTALLED_MOUNT_TRACE=1 RUSTC="$RUSTC" \
  installed-login-owner installed-root-base >"$out/build.log" 2>&1
bash "$suite/coff.sh" "$out/build.log" "$out/coff"
CC=gcc OPT=2 PROBE=0 bash "$suite/host.sh"
CC=clang OPT=0 PROBE=0 bash "$suite/host.sh"
CC=gcc OPT=2 PROBE=1 bash "$suite/host.sh"
CC=clang OPT=0 PROBE=1 bash "$suite/host.sh"
CC=clang OPT=0 PROBE=1 bash "$suite/replay.sh" "$suite"
```

- 基线及候选均按上述开关构建，未封装 `kernel.base` 共 700928 B，SHA-256 均为 `c65b7afa72cff5d3a52b0bd53a1cd2164f8eb00dd1f3fb83dbb9de93930484f2`，五个用户 ELF 逐一相同；构建不把库或登记调用编入部署入口。COFF 试链用无实例的 Rust 转发类型强制保留原凭据与终端登记、记录读端、原核验器和供应商函数，检查 COPYRIGHT 恰一份，未启动此试链。
- 宿主链接真实 `process.rs`、`protected_console.rs`、`tty_input.rs`、`reader.c`、驻留凭据及保管库。链接包装器仅截获并转交两张真实的表及 PBKDF2 调用；经原终端 hold、bind、begin、poll、capture、submit、cancel、detach、release，调用私有 `verify` 走 `Review::lookup`、`Attempt::check` 和 600000 轮 PBKDF2-HMAC-SHA256。每场景独立进程，合成输入和记录通过匿名管道交付，不写日志或文件。输入不可用于部署。
- 测试直接调用凭据表的预留和绑定，不经过真实启动发令账本建组。受保护记录读端使用 **ABSENT 启动前资格分支**，并没有实际 READY 或任何启动后授权；名义的就绪资格、原始任务、服务标签、临时借用和抽样均由宿主建模。测试会话端拒绝一切授予。
- 两种编译档（C 均 O2，Rust 分别 O2、O0）各自对原始源码验证 A/B 各 137 个场景。覆盖 15/32/256 字节和首尾空格、短/超长拒绝、回删与整行取消、空轮询、名称及尾部、保管输入非法字节、错名或核验失败、重复提交与核验、变更全部 30 个租约字、错误终端关联号、私有租约和凭据代次、时钟回退/饱和/正好到期、记录或核准对象变化、随机量失败、掉线、撤销、解绑和延迟回执。已核验也拒绝会话、PTY 或首任务声明。
- 两档另在临时副本加只看阶段和是否全零的检查，各自 A/B 各 143 场景；这些观测不进入产品。160–165 在保管槽写入后或领取复制后、发布前注入超时、撤销或授权取样失败；检查放开保护前保管槽已擦除，领取失败时核验临时区也已清零。170–188 验证同一工作绑定中的错误请求、创建标识、修订、原截止均不能重试，错误任务、嵌套保护或不属于当前尝试的工作不能撤销新输入。补充 189–195 在同一终端实际收取两次不同序号，迟到的首轮取消、提交及核验不会清掉第二笔；A/B 各 7 例。
- 初稿静态审查发现失败清理可能误用调用者给的请求号，领取后复核失败又可能在开抢占后才擦核验临时区。改为依据独立核准的原工作身份，在单层保护内复核、领取及处理失败后才交还调度；补了上述负例。首次宿主试链漏了进程会话检查依赖 `os_user_space_shell_live_v1`，链接器拒绝，未执行场景。补齐宿主专用的禁止调用断言后复跑，禁止调用点未触发。

## 关键输出及完整日志摘要

```text
COFF retained custody callbacks and verification path. No provider, boot or approval.
layout=1 probe=0 137 independent process scenarios passed
layout=2 probe=0 137 independent process scenarios passed
layout=1 probe=1 143 independent process scenarios passed
layout=2 probe=1 143 independent process scenarios passed
```

| 运行 | 完整日志 SHA-256 | 结论 |
|---|---|---|
| edd904d 基线构建 | `1032c94fa254fbd30d315951cfc3ae091d4b5fccb7a530852901b4666f87f2b5` | 通过 |
| 初稿构建 | `73c5df7015c0220703c22220522d76b2924e32e7a59b84f6070521f2fe70a232` | 构建通过，静态审查后改动 |
| 修订后候选构建 | `5faf711fb76097a59414c44d88bf627c877460fcec8f10f9bd38ee643bc1d44b` | 通过，未启用部署 |
| COFF 私有试链 | `b840745b7abe44e66847fb873dfd26c8d8099d0d8c10f907c9619639aed79d34` | 通过，未执行 |
| 首次宿主链接 | `bf4149408750b9be7dc40ec2399fe55307ef247d67db0114e2574cdf4d74d339` | 缺少禁止调用断言符号而失败，已修正 |
| GCC + Rust O2，原源码 | `bc1d7deb572de74feb06370387c82b272d2b95c9a77a78a5fe4dc3ba2acfe275` | 274/274 |
| Clang + Rust O0，原源码 | `32291032e705a08a4e440662f07e0e5f86dfda254b4ae1b096ca503c4031eca8` | 274/274 |
| Clang + Rust O0，临时观察副本 | `b6ec52f86bf851144e45c11d4ce827d2af3e4c901f937f3ff1511bc9746c0580` | 286/286 |
| GCC + Rust O2，临时观察副本 | `49627eec56649089c14540046923f63deaffc5468d6c8a2a640ee76df3e25bb1` | 286/286 |
| Clang + Rust O0，两轮补充观察 | `bf44f86414ede2605cc3cc786ff9a4ee4556ef1baf45b49706cd9ad64827ec16` | 14/14 |

## 独立复核

在干净基线另建检出，与被审查的候选树逐一比对后，复跑上述构建、GCC O2 原源码 274/274、Clang O0 临时观察 286/286 和 COFF 试链。另将当次生成的五个 ELF 摘要用于现有受保护控制台宿主用例，GCC + ASan/UBSan 与 Clang 各 5 档通过（无设备、无 Vault、迟到提供者、布局 A、布局 B；每有效布局 240 个篡改位置），其 Vault 和会话仍使用原测试替身，不混同此次真实库宿主串测。

- 独立构建完整日志 SHA-256：`8dcd834b471c347145c5ff6a482b297b35c39cf6ad65d78a99dad2fed7335c69`；通过，kernel.base 及五个 ELF 摘要与基线相同。
- 独立宿主和试链输出摘要与上表相同。原控制台两档完整日志 SHA-256：`6360a7c76d664a8bb84f87e5fbe67a4358c43d6e9272f16ffca5304635ed38b6`；`CONSOLE_HOST_PASS`。
- 同一树的独立源码审查通过；未运行来宾。当前只推进根卷首次读取主线，阶段 3A 勾选 0/87；未根治旧首读超时，也未验收启动或真实登录。
