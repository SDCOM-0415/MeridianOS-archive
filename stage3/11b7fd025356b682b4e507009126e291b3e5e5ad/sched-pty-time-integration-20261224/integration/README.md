# 最新主仓基线的默认集成复验

- 2026-12-24 UTC 09:08:55–09:10:56。起点为公开主仓 `11b7fd025356b682b4e507009126e291b3e5e5ad`；整合候选本地提交 `0fc3efe09885b1d396bbf56c4249a87c7f5b4fa4`、测试树 `b57020acb16cb3c26d431f83ab8b621a598f5394`。不代表主仓已合并或 3A 已验收。
- 独立干净目录运行 `make tools` 和 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`，工具由主仓固定至 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`；x86-64 Debian 13.7、Clang/LLD 19.1.7、Rust 1.85.1、QEMU TCG 单核。7 个产物与只差 AGENTS.md 的独立整合检出逐字节一致，来宾前后摘要不变。
- 启动：`scripts/qemu.py --build build --firmware <bios|uefi> smoke`；用同一固定测试来源的 `boot.py <记录目录> <bios|uefi> <build> default <iso|usb>` 驱动只读 Live。每种固件跑 smoke、ISO、raw USB，仅串行，用专属临时盘。6/6 首次通过；四个 Live 组零写、零 flush，普通 smoke 临时盘读写还原，不算零写。未验证真机和 KVM。26 张屏幕 PNG 都来自真实 QMP；本补充不附截图。
- 默认 Legacy Live 1,018,880 B，原上限 1,031,680 B，余 12,800 B。另在同树独立干净构建 `IPC_CLOCK_QUERY=1 IPC_WRITABLE=1` 为 1,029,632 B，余 2,048 B；该组合在这个集成树只做宿主构建与 check，不能当作配置组合已双固件验证。
