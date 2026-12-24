# 手动重试在后续整合树上的容量复核

独立产品候选 `6cce12c` 的双固件成功记录见 README，不能直接套到后续整合树。复核候选为本地 `98d2166bb10d69d1e4d11c518c73eb93fb9cd333` / `f4e3f95b02553d5183776a12aaf3196f28cfdad8`，父 `be56a8e21c38ff5936a9cd722e566acfd088eec5`。

2026-12-24 UTC，固定工具 f3a1cfb、Debian 13.7、单线程干净构建：`make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 IPC_CLOCK_QUERY=1 SERVICE_RETRY_POLICY=1 all check iso usb`。Live PE 1,032,192 B，超过原 1,031,680 B 上限 512 B，包装器退出码 2，原始摘要见同目录。未生成这次的 Live ISO/USB、未启动、未推送该试验树。已保留容量守卫，不通过削减默认功能或扩大上限绕过。

关键段：`bios_image.py: error: PE exceeds the BIOS payload limit (1031680 bytes)`
