# 阶段 3A-2：两个内置 ELF 实例的独立退出记录

主仓候选 `c12915bb0b9722a9a97c76e8c439d4743a68cf31` 与实际受测的本地提交 `2a8943a5848fd8efd66a97702563b529852f7885` 有同一源码树 `1e97633f195c6b93bebbd64fbeefd12243a55eed`。独立候选 `95fddfadc8901a9348e9cd851b9584496e109c17`，树 `7b2aa9f6668c94df2ebacc09455756329f69142a`。合入保留了 VFS 和 IPC，不把内置样本接入这些服务。

2026-12-23，Linux 容器、Rust 1.85.1、Clang/LLD 19.1.7、QEMU TCG。默认构建和 `EARLY_RUN=1` 分别从干净检出执行 `make --jobserver-style=pipe -j2 BUILD=build/<variant> all check iso live-usb`（启用时补执行开关）。实际启动目标是同一批产物的 Live ISO：SeaBIOS 和 OVMF 均真实获得两个不同的用户 CR3，两例分别 CPL3 退出 42 并独立释放，恢复 kernel CR3、清空 RSP0、关闭临时门，随后 TTY / sched / mem / shutdown 正常。复现脚本、实际图像与 QMP 日志见 `integration.tar.xz`。

[独立复验](independent-report.md)还覆盖三组构建配置、正式双固件 smoke、22 次专项（10 正式、12 独立夹具）、第一个实例故障或超时但第二个正常结束、同虚拟地址 BSS/栈数据相互独立、22 个私有页清零，以及无效或已回收句柄拒绝。独立证据包含 100 张实际截图。

此机制默认关闭，只运行同一个受信内置静态 ELF 的两个实例，依次执行而非通用进程调度。仅有内核侧状态查询和一次回收；没有阻塞等待、公开 syscall、用户态 IPC 或普通第三方程序加载。3A-2 仍未完成。

最终集成树的默认构建还通过了 SeaBIOS/OVMF 原版 smoke，未进入 Ring 3。启用执行时实际 PE 大小为普通 389632、Live 844800 字节。上述日志与软件环境记录一并归档。
