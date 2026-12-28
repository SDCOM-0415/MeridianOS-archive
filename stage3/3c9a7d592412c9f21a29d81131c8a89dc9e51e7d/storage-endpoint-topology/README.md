# S3-DEV：磁盘详情使用同一份只读端点记录

2026-12-28（UTC+8），主仓 `3c9a7d592412c9f21a29d81131c8a89dc9e51e7d`，基准 `38eb4df5935e84391de286bad50c19cf70b9abf1`，发布树 `0d03c7d6fbdda5c3b908f7f694f349d4007e2f27`。隔离 Linux x86-64 容器，QEMU 10、TCG。

在源根执行 `bash /证据目录/host.sh`。GCC+UBSan／Clang × INFO/AHCI=00、10、11 六档通过。使用真实 PCI 缓存查询、存储端点和模块借用源码，存储对象与模块引用为宿主内存夹具。覆盖确切上游／缺快照／错 PCI 身份、无槽、超清单上限、部分几何、AHCI 缓存退役、旧接口尾字段缺失/版本不符、空函数、引用归还失败；没有硬件或分区 I/O。旧模块借用仍使用原前缀长度。

分别执行 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso` 及相同命令附 `DISK_INFO=1`。默认与可选两档均通过；各 5 个 C 与 23 个 Python 宿主测试。关闭档与基准 Live/普通 PE 的 .text、.data、.early、.reloc 逐字节一致，.rdata 不同；不声称 PE 整体或 ISO 相同。普通嵌入 PE 的 .text 在开启档同样不变。开启档 Live PE 为 1,021,952 B，距 Legacy 1,031,680 B 硬上限剩 9,728 B；ISO 20,264,960 B，SHA256 `f51dc404907c43f213dcf458993e0457a6ec9f68a79f51d4f6b6d755e3726c66`。

在 20:08–20:12 独占窗口，根代理用 `python3 -B run-live.py SOURCE RUNTIME ISO_SHA TREE_SHA` 依次启动 SeaBIOS、OVMF；夹具以 `truncate -s 64M blank-ro.raw && chmod 444 blank-ro.raw` 生成在同一个独占目录。QMP 确认仅 TCG、无网络、只读光盘与只读合成盘（UEFI 使用独立变量副本）。盘的完整 SHA256 运行前后相同，为 `3b6a07d0d404fab4e23b6d34bc6696a6a312dd92821332385e5af7c01c421351`。两固件确实看到只读 Virtio `02:00.0`、直接上游 `01:00.0`、容量 67,108,864 字节；两张 PNG 从来宾捕获并与串口互证，随后两台来宾均正常关机退出。未测试真实硬盘或来宾 AHCI；不是安装、可写挂载、`/dev`、`/sys`、热拔插或普通登录验收，不勾路线图。

只附关键段和全量日志哈希，不保留原始全量日志、ISO、原始盘或验证包。
