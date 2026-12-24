# 3A-2：EventSet 完成环与内部 IPC 回复

- 2026-12-24 UTC。已测试父提交 `f93781b30445c609c0c19268be6288d7e54acfdb`、候选 `a33478a4d7d3ccdb7e5e3fe0304b824787148fa4`、树 `eb86b8ff5176def182f572dbb34f56cfea8ab43e`。验收尚未代表最新主仓集成。此为局部内核工作，不是用户进程 IPC，3A-2 仍未关闭。
- 环境：x86-64 Debian 云容器，Rust 1.85.1、Clang/LLD 19.1.7、NASM 2.16.03、GCC 14.2，QEMU TCG 单 CPU，无网络；SeaBIOS 与 OVMF。固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。
- 命令：干净检出 `make tools` 后 `make -j2 VERSION=dev all check iso usb`；分别测试默认、`IPC_CLOCK_QUERY=1`、再加 `IPC_WRITABLE=1` 及 `EVENT_SETS=0`。默认及开启后各运行 `make VERSION=dev smoke-bios` 与 `smoke-uefi`；开启后在两种 Live 介质执行 `ipc-clock begin/status/cancel` 并交换 VT。
- 结论：4 种干净构建通过；8 轮实际 QEMU 通过，112 项 Live 校验、24 次真实回复。4 轮 Live 零写入、零 flush；原版 smoke 仍向专属测试盘写入并还原，不计零写。默认 Live 1,018,880 B；启用时钟后 1,028,096 B，余 3,584 B；再加可写通知 1,030,656 B，余 1,024 B。未验证任意开关组合。
- 宿主：4,088 组穷举、131,072 步、4,096 次普通事务；后续同一集合混合八来源 1,024 轮、12,288 次逐字节核对。首轮 LeakSanitizer 在容器内因 ptrace 不可用退出，保留其摘要；随后 C ASan/UBSan 关闭 LSan 重跑通过，不声明通过泄漏检查。
- 按 11b7fd0 只留关键段、原始日志哈希和每固件最多两张实际屏幕 PNG。无镜像、原始帧或 tarball。本批 IPC 每种固件只留一张回复的关键画面；取消结果留串口摘录。
