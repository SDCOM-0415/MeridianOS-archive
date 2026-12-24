# 审阅树 f3cfb9d 的默认构建及双固件验证

2026-12-24 UTC 10:40:18–10:41:46。主仓基线 `11b7fd025356b682b4e507009126e291b3e5e5ad`；实际测试本地 `f3cfb9dbe8456528ffbd5fa3ee218ce4635e446d`，与审阅分支提交 `5ebba1a983229519c5fbd7d474835d2172edcba6` 的树 `b0303c183bf05b73c0b679a756285e7f851def46` 相同。完成的是默认集成回归，不是整个 3A。

干净环境 `make tools` 后 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`，固定工具 f3a1cfb，Debian 13.7 x86-64、Clang/LLD 19.1.7、Rust 1.85.1。Live 1,019,392 B，余 12,288 B，不改变上限。原始构建日志 SHA-256 `7e7165cd0dad877932272372d75ee8ff4ec2b06965edcc320156647de2dc63d3`。

SeaBIOS 和 OVMF 各跑单核 TCG 标准 smoke、ISO 与 USB，固定脚本 `qemu.py --build build --firmware <bios|uefi> smoke`，以及原有 `boot.py <记录目录> <bios|uefi> <build> default <iso|usb>`。6/6 首轮通过、7 个产物启动前后逐项摘要相等，四组 Live 零写、零 flush。标准 smoke 向专属模拟盘写入再恢复。共 26 个真实 QMP PNG 保留本地，本补充不添加图片。
