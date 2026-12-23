# 阶段 3A-3：VFS 固定单根路径分派

主仓候选 `825e9c15b1e7573dd2b28671707a661fab8b1a6e`、集成测试本地提交 `34a2cf2eda10f99dc2ae349b5a53b04c832f7bde`，共享源码树 `ea3d38a45dc7282f9a44068307f57b9ad7920f14`。独立实现 `6de7f2e6a0d677447bf84d32a0168ffb53247481`、树 `59fb69a3fb03fba2cccb8c6e448d15bfc8d933e6`。

内核只读快照接口支持统一绝对路径：RAMFS 作根，`/mnt/data` 可显式路由到已经在线的 FAT32 DATA，默认关闭，不自动挂盘。该路由关闭、后端消失或读取出错时，不落回同名 RAMFS 路径；`/mnt/data2` 不匹配该路由。原显式后端 ABI 与 Shell 不变，已打开的快照不会因为路由改变而被替换。保留锚点不是可枚举目录，不是通用挂载系统，不包含目录枚举、写入、用户权限或真实根切换。

2026-12-23，Linux 容器、Rust 1.85.1、Clang/LLD 19.1.7、QEMU TCG。独立复验和失败记录见 [报告](independent-report.md)。集成的测试代码仅放在独立临时检出及存档，不进入主仓；证据和复现材料见 `integration.tar.xz`。

独立验证：默认与关闭 RAMFS 两种干净构建、SeaBIOS 与 OVMF 原版 smoke、六次实际来宾夹具（654 项断言）和 60,000 轮宿主用例通过。六个临时盘零写且零刷盘，整盘摘要相同。保留首轮 freestanding 链接错误及一次 OVMF 固件超时；延长等待后同一映像通过。

最终集成树通过干净 `make --jobserver-style=pipe -j2 all check iso live-usb`、两条原版 smoke、六次夹具启动（重复验证 654 项断言），6 块临时盘零写入、零刷盘、摘要不变。两条 DATA 故障场景均观测到一次故障读取，未误走 RAMFS 对照文件。单列 PNG 来自这批集成启动。
