# 草稿保存预留：审阅树集成复验

2026-12-24 UTC，实际本地候选 `8aa54415e500ab0ff1323cd4a5dbd5ec28e569ab` / 树 `ad1a03d7013dc06eff83159107274e6b590ecbaf`，基线 `3118fd7`。独立 `f499750` 的证据见并列小节；不把两个树混同。

固定工具 f3a1cfb、Debian 13.7：默认和 RAMFS_PAGES=1 分别干净运行 `make tools` 与 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`。默认 Live 1,018,880 B（余 12,800）；分页 Live 1,024,512 B（余 7,168）。完整日志摘要：默认 `9ebec5ba6491e45639825492a69f6d4c80caed718d75d7226fb562927682e0b6`；分页 `b6ef072234bf5ad70f18fa4e8e30b206f6928de932a24895416dd137c7149bd3`。

单核 QEMU TCG 独占，SeaBIOS/OVMF 运行标准 smoke 两次、默认和分页的只读 Live ISO 各两次，共 6/6。所有常规、旧文保留、末槽竞争、满盘重试、取消、PS/2 双 VT、祖先保护和页/槽回收实测通过。四个 Live 的 QMP 启动和退出读写统计相同（零新增读、零写、零刷盘），盘摘要和产品均未改；普通 smoke 仅向隔离临时盘写后还原。此轮不声称 USB 启动或真机。

预检第一次直接调用未设置执行位的外部 shell 夹具，退出 126 且未启动 QEMU；随后按原夹具使用 bash 运行通过，不更改产品。真实屏幕保留在本机，本轮不增加公开图。
