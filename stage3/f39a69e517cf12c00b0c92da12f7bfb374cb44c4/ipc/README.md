# 阶段 3A-2：带可撤销授权的内核 IPC FIFO

主仓候选 `f39a69e517cf12c00b0c92da12f7bfb374cb44c4`，实际集成测试的本地提交 `b2b2e3c2242dc0f7ed55e96f212ffd2f2077b978`，源码树 `f16b6c429b15c7666b22f587ea5698a9be8e402c`，与主仓候选相同。独立实现 `2df41ba047b7b5b13685b93ae71480f64ab70ef4`，树 `a0a11cb9600c334d6da1d9f814b2f8a8f1876f92`。

仅可信内核线程可用。定长、非阻塞消息支持独立收发授权、退役、撤销及 stale 句柄拒绝。默认链接接口但不会自动分配端点；可用 `IPC_ENDPOINTS=0` 裁剪。未接用户进程、正式 syscall、阻塞等待、服务发现或进程退出挂钩，不勾选整个 S3-IPC。

2026-12-23，Linux 容器、Rust 1.85.1、Clang/LLD 19.1.7、QEMU TCG。集成树干净 `make --jobserver-style=pipe -j2 all check iso live-usb` 与标准双固件 smoke 通过，默认映像核对 9 个内部 IPC 符号。双固件的真实内核线程交接测试来自插入临时探针的单独检出，探针没有进入主仓。

独立复验两种配置各通过双固件 smoke、关闭后无 IPC 链接符号，宿主检查覆盖 FIFO、队列空满、迟到句柄、无效长度、所有者和撤销；真实来宾每种固件中运行 7 组断言、2048 次生命周期与 128 条内核线程消息。见 [独立复验报告](independent-report.md)。

集成树的 IPC 外置夹具同样在每种固件完成 7 组来宾断言和 128 条内核线程消息。正式集成树另以 `BUILD=build/ring3 EARLY_RUN=1` 干净构建并在两种固件启动 Live ISO，内置样本仍退出 42，TTY 与调度继续工作。普通 PE 387584 字节，Live PE 840704 字节。本项证明两增量共存时不影响先前试验，不表示 IPC 已接入 Ring 3。日志、实际帧、构建与临时夹具源码在 `integration.tar.xz`。
