# 挂载服务首条观察：批量核对父任务的只读槽

2026-12-31，Linux x86-64 云容器，宿主原生，无 QEMU/KVM。主仓 `74af5553448d3724802ea65531582ffc3ecd1d68`，树 `4f6e0a4391c0c6b2469dfa97ffa73f37703c853f`。对照 `e7cee44767f40018e858b716aaac7d7ddd34dc3c`。Rust 1.85.1，Clang 19.1.7、GCC 14.2.0。

**结论：** 在相同的已绑定挂载服务首条 184 B READ 上，单方终端活性回调和单方凭据活性回调各从 230 次降至 40 次。完整请求仍执行 6 次时钟采样，成功的输出、失败状态和交付次数与对照一致。这里计量回调次数，不是经过时间、真实 I/O 次数或虚拟机节拍，不能据此认定原有超时已修复。

## 计数口径

- 按一次 `process_native::dispatch` 到返回计数。先经同一分派完成独立的 160 B BIND，再只统计其后的第一条 184 B READ。对照与候选均由同一宿主驱动调度，调用真实进程账本、内置授权者、私有 IPC、存储代理的 `Registry::step` 和 `Mounted::sample`。首任务建账、调度与内存映射、时钟、硬件、卷回调和外部活性来源是合成边界；不加载真实账户，不执行来宾程序。
- 原路径每轮核对父身份，前后各一次 `current`，中间 20 个槽又分别进入整组复核。内置双表均成功登记且不可替换时，在一次借用内逐一描述并核对这 20 项。仍保留父身份前后两次、批次入口一次及子项一次当场复核；没有跨请求或跨介质访问存活的授权缓存。外部 v1 仍逐槽回调，内置查验失败不重试。
- 仅有 init 和 mountd、没有其他并发队列项的正常路径，两种布局结果相同。以下均为自该条 READ 开始的**累计**值，不相加。

| 边界 | 对照 | 候选 |
| --- | ---: | ---: |
| 子项入队前时钟 | 69 | 12 |
| 首轮 pending 时钟 | 115 | 20 |
| 代理首轮 READ 时钟、首次卷 RECHECK 前 | 138 | 24 |
| 第二轮 pending 时钟 | 184 | 32 |
| 代理第二轮 READ 时钟 | 207 | 36 |
| 完整分派返回 | 230 | 40 |

## 构建与验证

同一命令在两个独立源码树运行，仅生成未封装模板和专用库：

```sh
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 \
  NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 INSTALLED_AUTHORITY=1 \
  INSTALLED_LOGIN_FILES=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_TRUST_RDSEED=1 INSTALLED_LOGIN_WORKER=1 \
  installed-login-owner installed-root-base
```

- 两次均通过，PE 模板 879104 → 880128 B。五个原生 ELF 逐字节相同。PE 尚未封装，不能用原先批准的摘要代替新版本。
- 另以同一程序摘要和 `rustc --edition=2021 --target x86_64-unknown-uefi --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=2 -C no-vectorize-loops -C no-vectorize-slp -C no-redzone=yes -C opt-level=s --cfg os_installed_init --cfg os_native_context --cfg os_native_gate --cfg os_service_tasks src/kernel/process.rs` 的部署核心档及另加 `--cfg os_installed_authority --cfg os_installed_mount_trace` 两档分别编译。四份对象均成功；未选内置授权者的目标对象大小 76341 → 76715 B，**不宣称二进制相同**。
- 专用临时宿主驱动在 A（根卷目录）与 B（同盘独立 HOME）分别运行 `CC=gcc OPT=1 WIDTH=23 bash host.sh`、`CC=clang OPT=2 WIDTH=23 bash host.sh`，候选仅将预期每轮检查数改为 `WIDTH=4`。宽度仅用于断言及对齐回调观察点，不进入目标代码。每个场景新进程，宿主夹具不作为部署来源。每档每布局 135 项，基线 540/540，候选 540/540；按场景对比状态、字节数、回调式卷观察与交付次数、时钟次数，成功回包另逐字节对照，均一致。
- 每组包括 80 项终端/凭据在各保留检查点失联、40 项父任务局部编号和对象不一致、3 项独立 v1 来源（完整、拒绝、不可替换），以及 12 项正常读、期限到达、卷异常、输出不可用及读前后失联。失败均无成功复制，失联后恢复回调不能让原组继续。正常 READ 后另检查 READY 发送与 init 实收分离；不测试全部服务就绪。
- 初次宿主驱动因测试端 `unused-braces` 在 `-D warnings` 下未编译，删除多余花括号后对照 A 初测通过，扩充为上述矩阵；没有把初测另加进总数。`git diff --cached --check`、文档新链接和代码围栏检查通过。

关键摘录：

```text
A baseline  status=0 value=184 observed=1 copied=1 terminal,credential=[230, 230] ticks=6
A candidate status=0 value=184 observed=1 copied=1 terminal,credential=[40, 40] ticks=6
B candidate status=0 value=184 observed=2 copied=1 terminal,credential=[40, 40] ticks=6
custom v1 scalar slots=20 current=2 accepted=true
custom v1 scalar slots=20 current=1 accepted=false
A 184B sha256=1b399c04a5da43cfd615c0a0b3619cb20649b328295f7e3cc7b00a49e9730132
B 184B sha256=d389e490e656fa527df10f1a4abdad2426c1924b98a91907c102a10c6372bc8b
```

## 完整日志 SHA-256

- `baseline.log`（对照目标构建通过）：`a72d1b561a4cc92d98b31a44623bc8bce854a1068af61416f7a445893a5b2b86`
- `candidate.log`（候选目标构建通过）：`117119e8d7bcf012eda440d8b7fe924975311447d74cc919d681ef4e0d5f8bda`
- `disabled.log`（部署核心与独立授权档对象编译通过，关闭档非字节一致）：`57ca244cc420ce278be582b194ec6799292f7e28f2b5f396147bfb152ad01831`
- `base1.log`（初次宿主驱动编译失败）：`c182f6701b10e721b6a94cc708dee56ace7d678ae8fd4d73a81f1c5e26278603`
- `base2.log`（修正驱动后的 A 初测通过）：`cecb847e5cdfdf23ad895c4818bf5f470819607acfc656a7cb95b7e19dd4e56a`
- `f-base-gcc.log`（GCC 对照通过）：`ee29010b461cf610771f573cd54504120025accc5de5bbb32542bc1c86cbe89a`
- `f-new-gcc.log`（GCC 候选通过）：`92e27371e046d7d35ca655a6db3496da5487691685e06f91e66a8fef2ead4ce4`
- `f-base-clang.log`（Clang 对照通过）：`0e7b8fac048aaa55e7e0f253587dd13ab9433d01ed788ba259aee2008b31f3e9`
- `f-new-clang.log`（Clang 候选通过）：`9bdd0608e8f902510c8be743df2b584616671baf58713d28f68242e61df7225d`
- `verify.log`（场景、回包及 ELF 对照通过）：`7a637b5b1dc99763d3fd2bebaeb57d4d23397fa936e05ed8c1a8008f4ddc4504`

未验证：此环境没有独立核准的同版测试介质及实际部署保管方，未执行部署来宾或双固件启动，故无画面截图。未验证真实 PS/2、真实读盘耗时、监督者收到整组 READY、登录提示、Shell 或 HOME。未打包 ISO、打标签或发布版本，不调整路线图勾选。

[独立复核：完整往返回调计数](independent.md)
