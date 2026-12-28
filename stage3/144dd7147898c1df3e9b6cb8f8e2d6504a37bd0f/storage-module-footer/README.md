# S3-DEV：`pci tree` 中的存储模块只读台账

2026-12-28（UTC+8），主仓 `144dd7147898c1df3e9b6cb8f8e2d6504a37bd0f`，基准 `8564e80e28c292877ce4de9986f8d58927bfe6c7`，发布树 `ce3c8bef94458d854c8fc995f511dcf64210b063`。隔离 Linux x86-64 容器，QEMU 10、TCG。

在源码根执行 `bash /证据目录/host.sh`。GCC/Clang 开关矩阵均通过：关档编出页脚，开档各 13 项，覆盖 inactive/pinned/in-use/无台账阻塞、缺失、忙、错模块或坏计数；只替换只读返回和文本输出。报告不写引用票据、设备数据、对象地址或依赖 ID。以常规 Shell 配置用 GCC `-E -P -DOS_MODULE_STOP_DIAG=0` 对照基线与候选的 shell_tools.c，预处理输出逐字节一致。不是给普通用户的 module stop 入口。

`make -j3 MODULE_STOP_DIAG=1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso` 通过，含 5 项 C、23 项 Python。Live PE 1,022,976 B，距 Legacy 1,031,680 B 上限余 8,704 B；ISO 20,269,056 B SHA256 `0be93ed5bd4794c7854c7b67a6a88c13a7aac240cbfe2766286f8d82295e591f`。

在 20:18–20:22 独占窗口执行 `python3 -B run-live.py SOURCE RUNTIME ISO_SHA TREE_SHA`：SeaBIOS、OVMF 顺序冷启，QMP 确认仅 TCG、无网，只有只读 Live ISO 和固件（UEFI 另用私有变量副本），不接数据盘。两边 `pci tree` 均显示 `storage-module: pinned refs=0 dependants=2`，随后正常退出。两 PNG 实际来宾画面与串口互证。没有执行 stop、release、接设备、重绑、安装或 HOME 操作。模块状态不能推断某盘在线；诊断不代表能安全退役物理设备，不勾路线图。

只保留关键段、完整日志哈希和两张 PNG，不提交 ISO、原图、原始日志或验证包。
