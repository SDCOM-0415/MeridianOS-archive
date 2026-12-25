# 同一内核 worker 收发绑定：Live 双固件

2026-12-25 UTC，主仓 `3f7d5de644ca7e15ad90720740a2f5f1fbfb6f6d`，代码树 `2676ea75341f76203bd9c8a342ff93d9258d8f7f`。[宿主与构建回归](ipc-worker-send.md)单列。双开 `IPC_CLOCK_QUERY=1 SERVICE_RETRY_POLICY=1` 的同一原始 Live ISO，Live PE 1,027,584 B（余 4,096 B）。

05:18:01–05:18:17 UTC，独占 QEMU Q35 TCG，单核、256 MiB。SeaBIOS、OVMF 各一次；只读 ISO，无网络或硬盘，OVMF 仅独立临时变量。TTY 验证 `version`、`ipc-clock begin → cancel → begin`，正常回复分别为 940014180、950014331 ns，读取后 idle；另测 `begin → cancel → status → status`，依次 pending、cancelled、cancelled、idle。光盘零写、零 flush，前后摘要一致；通过 ACPI S5 / UEFI ResetSystem 正常关闭，退出码 0。

[SeaBIOS 实际画面](bios.png) · [OVMF 实际画面](uefi.png)。只存关键画面及摘要，不存全量日志或构建物。故障回滚、归属检查和退场测试是宿主结果；客机只验正常时钟查询和取消/读取，不是普通进程 IPC，不勾 S3-IPC。
