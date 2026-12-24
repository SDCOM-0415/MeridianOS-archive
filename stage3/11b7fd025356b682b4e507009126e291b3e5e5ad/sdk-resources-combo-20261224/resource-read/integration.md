# 资源读取的整合宿主复核

本地 7be3787194971e0f01a49847eac98507b5dd12f5 / tree 7cb6e4cf35eb4fd84a92b6ea3525848aec62dee3，2026-12-24 UTC，Debian 13.7，固定工具 f3a1cfb，标准干净 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 LIVE_RESOURCES=1 LIVE_RESOURCE_READ=1 all check iso usb` 通过。Live PE 1,022,976 B，原 BIOS 上限不变，余 8,704 B，RSC 37,978 B 与独立候选逐字节一致。

对照真正启动过的独立版本：普通 PE 与普通 BIOS 媒体各差 8 B CodeView 标识，Live PE 差 20 B（各 8 B 内外 CodeView 标识、4 B 内嵌普通 PE 的校验）。ISO 与 USB 有传递差异（72 B 和 40 B），不声称总镜像全等或该整合树已启动。此前独立 QEMU 结论只对应原测试树。

完整原始构建日志 SHA-256 `cd3c1f4ebfeebf1c2ac5f2c28f49ca35ac4affbe8d1f7180080ba475a7ca6a55`，无镜像或原始日志入仓。
