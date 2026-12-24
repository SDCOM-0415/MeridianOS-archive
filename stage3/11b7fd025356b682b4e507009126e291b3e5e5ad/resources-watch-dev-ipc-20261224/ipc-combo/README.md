# 最新整合树：两个 IPC 可选项同开

2026-12-24 UTC 09:23:00–09:25:52。主仓基线 `11b7fd025356b682b4e507009126e291b3e5e5ad`。本地验证提交 `0fc3efe09885b1d396bbf56c4249a87c7f5b4fa4` 对应审阅分支 `389786a042c0b606344398afca7ea6b69d4f8954`（同树 `b57020acb16cb3c26d431f83ab8b621a598f5394`）。未合并到主仓 main。

干净构建：`make tools`；`make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 IPC_CLOCK_QUERY=1 IPC_WRITABLE=1 all check iso usb`。锁定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，Debian 13.7、Rust 1.85.1、Clang/LLD 19.1.7。Legacy Live 1,029,632 B，原容量上限 1,031,680 B，余 2,048 B。

SeaBIOS、OVMF 各用 QEMU TCG 单核 256 MiB 启动独立只读 ISO 和 USB，命令 `python3 -B live.py <记录目录> <bios|uefi> <build> enabled <iso|usb>`。四组实测通过，112 项真实终端检查和 24 次 IPC 时钟回复。两块测试介质各组零写和零 flush，构建产物启动前后 7 个摘要一致。此次验证的是两开关同开时已有 IPC 时钟入口，不声称用所有写就绪 API 或已实现用户进程 IPC。

首轮本地包装器指向了另一次测试的记录目录，路径保护在启动模拟器前四次拒绝；完整日志只留 SHA-256。修正绑定文件路径后保护规则仍保留，四次真实来宾均通过。已有图片额度用完，24 张实图不再公开归档；无新增 PNG、PPM、tarball、原始日志或产物。
