# 已就绪存储服务在轮询和读之间收到停止：独立宿主复核

- 2026-12-26 UTC（北京时间 12 月 27 日），主仓提交 `2069066728068bf27a4996f56bdb4e3ef3730938`；基线 `e12076aa1645d625407218c8c9e57fd073c5c3a1`，本轮树 `01776d0e668c420482e6a4d0abab5aae1e31cf8b`。只改部署读取提供方、两服务共用的读取分支及说明；没有叠加前台命令、登录或诊断补丁。
- Linux x86-64 隔离容器，GCC 14.2.0 + UBSan、Clang 19.1.7、Rust 1.85.1、Python 3.13.5，固定工具提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。无来宾加速、联网或物理盘。**没有启动 QEMU，故无来宾截图**；`make check` 显示的固件与加速器字样来自启动器模拟。未验收普通登录、用户态运行、双固件或路线图整项。
- 独立补丁 SHA-256 `5e2feb532e28722dcf8e0fe0174faef64c6155dc7b8babbeef2e85d8912fd3b9`。独立索引重放、三份文件的 Git 对象和 `git diff --check` 均吻合。

## 通过范围

存储服务的空轮询之后、下一次完整读取之前，专用停止消息可能刚好入队。已交付 READY、仍在绑定中且读请求有效时，提供方不再采样，返回无数据的 `CLOSED`，不代收消息。仅当原服务从原接收端取得完整 `stop-v1` 才正常结束。这不是把一般拒绝、超时、短读或任意关闭当作成功。未改变首次就绪期限、启动选择或默认维护环境。

1. 独立部署构建通过，`kernel.base` 630784 B、`mountd` 7852 B、`deviced` 7669 B。另从同树空构建目录通过默认 `all check`：EFI 476160 B、BIOS 原始映像 1048576 B，surface、boot-map、tty、console、shell 和 23 个 Python 用例通过。
2. C 宿主适配器对两个服务、两个编译器各检查 56 次，共 224/224。观察到正常关闭只接受完整的七字节停止文本；首读、非整条档、异常状态及不符的消息均未被当成正常停止。
3. 单独在临时副本末尾加入私有单元入口，执行本树原样的 `Registry::check`、`Pipes` 和 IPC FIFO。只模拟时钟及单核保护边界、预先布置绑定和序号，**不执行注册授权、设备取样或完整调度**。是否编入 `os_installed_authority` 各一档；启用档另核对两条方向、授权与队列状态。每档每角色六种序号与就绪组合 × 三种停止状态 × 到期或未来截止 × 16 轮。共 2304/2304，其中 192 次关闭后原接收端只取得一次停止，1472 次拒绝、320 次到期、320 次具备采样资格。每组可重新取得并归还全部 16 个 IPC 主体。队列检查与 C 分支是两组独立实验，不把它们相加为一次真实进程间收发。

## 命令与关键段

从独立检出和空构建目录运行；`D` 为临时宿主用例目录，`U` 为临时输出目录。用例不内嵌进主仓或证据。队列脚本使用同基线的未变更 `meridian_installed_root` 编解码库，编译两档读取器和 IPC 对象并链接宿主入口。

```bash
common=(-j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328)
make "${common[@]}" all check
make "${common[@]}" PROCESS_TASKS=1 SERVICE_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 \
  NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 installed-root-programs
bash "$D/control.sh" "$U"
bash "$D/q/run.sh"
```

```text
Ran 23 tests
OK
PASS control role=1 samples=56 bytes=184
PASS control role=2 samples=56 bytes=120
PASS IPC/READ role=1 closed-and-received-once=48 denied=368 expired=80 eligible=80 principals=16/16-restored
PASS IPC/READ role=2 closed-and-received-once=48 denied=368 expired=80 eligible=80 principals=16/16-restored
```

## 完整记录摘要

以下每项均为通过；仅存名称、结论与 SHA-256，不含原始日志、可执行文件、镜像或验证包。

```text
1a03e1f0bf3609dad0f4ca53385dbdcb0d3a01f7c7edb9253d3a0585485fc51b  PASS  stop-build
b9690ddd36f4aa1e08bd5920c14d0ba005922a589600c90e713da36b3f37b7b8  PASS  stop-control
25fc787108d80f70fe3b8509ac22669013c051b0a4117edefcb44e793b3fca4b  PASS  stop-default
fe3680b2ae758861f74cf0fbb3fdf3ac114744e7d198d7f8cc382d755f85e335  PASS  stop-default-sizes
faa0242eb9aa571a95dc9c6a898b5277eb7947e252359ce6555082e272497449  PASS  stop-queue
b87a330a6196eb398959a4f14d518bee2a672bdf79c061cc2d2605ecb7b98d1e  PASS  stop-sizes
```
