# 阶段 3A-4：从 UTC 换算固定偏移的公历

主仓候选 `1d3e39301a00a5f7630b3af28adad60f44064609` 与正式受测提交 `2928737ffaf334cad9c9ebd7dba869baeba2acb6` 使用相同源码树 `a20b84ba595c1e9320d5930acc8424daa942ec34`。

内核可选纯转换接口，接受现有名义 UTC 时间和显式固定偏移（分钟，±14 小时），计算公历、ISO 星期及 12/24 小时字段。处理跨日、闰年和范围；错误返回清零。不改原 date、RTC、TTY、默认启动，不含 IANA 时区库、夏令时、NTP 或用户态 ABI。

2026-12-23；Linux 容器、Rust 1.85.1、Clang/LLD 19.1.7、QEMU TCG。干净启用/裁剪 all/check 与原版两条固件 smoke，另四次真实 SeaBIOS/OVMF 测试；临时盘 QMP 零写/零刷新、摘要保持一致。宿主 336,640 个 Python datetime 对照和 80 个边界/拒绝。未构建或运行 ISO/USB。32 张实际帧、非法开关记录和复现见[独立复验报告](independent-report.md)及完整包。
