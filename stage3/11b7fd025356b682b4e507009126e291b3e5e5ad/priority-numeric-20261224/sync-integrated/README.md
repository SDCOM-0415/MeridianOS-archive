# 普通互斥锁权重继承的整合回归

2026-12-24 UTC，实际本地 `7f893bc2d85d939626df1ce405328bcf34ba2694` / 树 `51223645c2b3cc75065c830cd25756211aa2873d`。独立 `4241201` 的 6/6 用例和真实 PIT 权重样本见并列目录；独立与整合不混称。

固定环境 Debian 13.7 x86-64、工具 f3a1cfb 阶段库，`make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb` 干净通过。Live 1,019,904 B，余 11,776 B；原始日志 SHA256 `164d67c248e9bf1dc03c5e270cda6c1ce301090754d4a7f31b78ed7cbf9de107`。七组真实 C/Rust 源宿主模型、等待/超时/保守退出/回收重跑通过。对照独立候选，普通 PE 与 Legacy 各 8 B 调试差，Live 20 B 含内嵌校验，整文件不同。

11:22:29–11:23:47 UTC，QEMU TCG 单核顺序跑 SeaBIOS 和 OVMF 两个默认标准 smoke，均冷启、复位、调度、VT、测试盘写后恢复通过。通过固定 `qemu.py --build build --firmware <bios|uefi> smoke`，7 产品前后摘要不变。这两轮不是零写盘的 Live；此小节不声称重新跑了独立外置探针或 Live 客机。真实图只留本地。
