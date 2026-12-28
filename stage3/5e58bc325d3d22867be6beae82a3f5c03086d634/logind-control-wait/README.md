# 3A-4：init / logind 有限期控制接收

2026-12-28（UTC+8），主仓 `5e58bc325d3d22867be6beae82a3f5c03086d634`，候选树 `4d02969d55abf4b04afe7deb5ccb5cc85e6558da`。对照 `6c75d11aaa35d1a1a85d5154a39e8476fa882608`。仅宿主回归及未封装部署模板，不是普通登录、来宾或整个阶段验收。

Linux x86-64 独立容器；GNU Make 4.4.1、Python 3.13.5、Rust 1.85.1、GCC 14.2.0、Clang/LLD 19.1.7。Rust 目标 x86_64-unknown-linux-gnu、x86_64-unknown-uefi 与 x86_64-unknown-none（后者由同版目标 sysroot 提供）。不运行目标 ELF、QEMU、固件或真机，无加速器、画面、截图、介质读写或生产凭据。

## 控制通道

在本证据目录运行，BASE 和 SRC 分别为上述对照和被测源码目录：

```sh
python3 tests/run.py "$BASE" --reference
python3 tests/run.py "$SRC"
```

原样编译 IPC v1、原生 ABI 编解码器、服务控制通道及登录入口/库。宿主检查把断言附到临时模块，复用原始角色和授权结构、live/check_workers、Exchange、poll、revisit、complete_poll、parent_io 和 dispatch。真实的 IPC 注册、双端授权、入队、接收与退役仅在宿主内存中发生。调用方、父任务外部核验、服务记录来源、映射、停泊调度、时钟、VFS 返回与输出区均为确定性夹具；不登记启动认证、控制台保管、账户或会话提供方。GCC/Clang 编译的是 SDK C 代码；UBSan 仅作用于 GCC 那组 C 代码，Rust 两组都打开溢出检查。

- 对照和候选各跑两组：Rust O2 + GCC O2/UBSan；Rust Oz + Clang Oz。每组分别关闭与打开部署授权。init 等 READY 与 logind 等 STOP，模拟从第 30 拍开始、原第 39 拍截止、每拍一次空轮询：每方向停泊/请求流水号消耗从 9/9 变成 1/1，仍在同一截止返回 TIMEOUT，复制字节数为零。这是特定交错下的计数，不是硬件耗时或吞吐测试。
- 候选每组关闭授权 456 个、开启 472 个有限期场景，两组合计 1,856 个。测两个方向、1/9/500 拍和 MAX−1 截止、VFS 返回真假、两边同时等待、错角色及错误消息、无实际入队的 SEND 不唤醒、发送后到期、重试到期、接收成功后跨截止、完整输出范围失效、映射及前置服务变化、失卷、退出、撤销与取消。授权档另测 IPC 主体退役。停止或就绪必须在重试时实际接收，单次入队不会直接设置就绪位。
- 另测零期限、禁止永久等待、已到期、先发后收、无控制对、重复收发、先 READY 后 STOP；每档 12 个存储角色 AGAIN 后的本地/代理、成功返回/失败返回、同代/跨代回归，共 48 个。每档用真实登录程序入口源码配宿主调用适配器，无受信交接均退出 5，只发生 INFO、PID、RECV、TICKS、WRITE，无 SEND、READ 或 SPAWN。
- 源检查：主题新增的两个相对链接均有效；主仓仅改 `src/kernel/installed_child_io.rs` 和 `docs/installed-system.md`，差异检查通过。登录仍传入 `Service::open_installed(None, ...)`；本次不引入 READY 触发、Broker 分配、身份或权限。启动认证、控制台保管、普通会话来源仍无实际登记调用。

关键输出（两组一致）：

```text
reference: receiver=0/3 idle_parks=9 seq=9 deadline=39
candidate: receiver=0/3 idle_parks=1 seq=1 deadline=39
host authority=false timed=456 zero/max/prequeued=2 absent_pair=2 paired_order=1 storage_post_again=12 logind_unassigned=5
host authority=true timed=472 zero/max/prequeued=2 absent_pair=2 paired_order=1 storage_post_again=12 logind_unassigned=5
```

## 部署模板

T 指向本证据的 tests 目录。在被测主仓先后执行：

```sh
cd "$SRC"
base() {
  make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798416000 \
    PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 "$@" installed-root-base &&
    python3 "$T/inspect_template.py"
}
base INSTALLED_AUTHORITY=1
base INSTALLED_AUTHORITY=0
base INSTALLED_AUTHORITY=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_LOGIN_FILES=1 \
  NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1 PROTECTED_CONSOLE=1 \
  INSTALLED_COMMAND=1 INSTALLED_COMMAND_IPC=1 INSTALLED_OUTPUT=1
```

三档链接通过；均仅有一个逻辑 256 B、磁盘 512 B、全零的 .mrdroot 槽，不是已核准或已部署介质。未改部署计划，不读取私有策略，不启用 PS/2 目标。kernel.base 大小和 SHA-256：

```text
authority  646144 e3e8a31cb920a3cfbfcea72964704444fb403e7c69760c091fef1b191e83dc9d
off        624128 0349777f046fdaf0dd1dd96442773b4e77a2eda49843dc5a7e72e7450977c28c
combined   714752 b6a509bd6f9862ca9995ccaf0c3bdb0a490791d3d9aad20e2f88a2ca3831f396
```

三档 logind 均为 14,258 B、0444、SHA-256 `3a462155868b84dfff0376db7fc9d62eb092ab8dcc9646b9643ffad869b5134f`；init 均为 8,401 B、0444、SHA-256 `c59d7578fdf6024cf86fc0d0ce33cd4ab22508be9ed6eb76d9ea8415b9de67f3`。模板链接不验证真实启动、终端、挂载、核验、授权、登录、Shell 或 HOME 持久化。

## 全量原始日志 SHA-256 和结论

```text
a99ede640ff831d99089c39ee1f91e68172658fc9a3b78be081c879906dd3da4  对照空等待复现
14713dfeb9e92c547a5bf07f7550cd60a2850e8c9c4d1fa7dd791bab83957318  候选宿主回归通过
ef797d08ceabb01ef76aff3e527d9417a9324c80084f92a8c135797defdf560e  授权模板构建通过
26e2cc2427d76edab52ab24d2743b1c32b2b27a621745270bc16f1340f735bcd  关闭授权模板构建通过
47c17702bae6ca40c9372c04fc952673d7895aec4bc4319892f7c01a6bcf810f  联合模板构建通过
5baea547a5658cde7a114014bf698d57af2ea4b1358cc9af6bad9854d15a96b5  主题链接与源边界检查通过
```

前轮基于 `a4fe3b6b81129ea9bfe21294385f227b732d5690`、候选树 `45f5b89b3c7b0213a42ecda3cdafd736a3a7d604`。首次宿主构建失败：`E0583: file not found for module io`，临时夹具模块目录有误；修正放置位置和多余导入，不改被测代码。前轮同命令的较小场景集和授权模板随后通过；同步 6c75d11 后按上述最终命令重做，不将前轮计入最终合计。

```text
60318db0fe8806df19c83ed71203e35c2882618130e51bb27e2b20b2e559cc64  前轮夹具构建失败
489e9bce3a073e16b561e52b5f6cb05a6371313b9ba9646706ab8d3e1c10abc8  前轮夹具修正后通过（每组 368+384）
a99ede640ff831d99089c39ee1f91e68172658fc9a3b78be081c879906dd3da4  前轮对照复现
b597b24e4ba68d3738bcb61103e017fe113162800998f587014998b0ca0d4c74  前轮授权模板构建通过
```
