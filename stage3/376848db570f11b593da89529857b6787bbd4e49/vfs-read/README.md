# 阶段 3A-3：RAMFS / FAT32 DATA 内核只读快照句柄

主仓候选 `376848db570f11b593da89529857b6787bbd4e49`，实际集成测试的本地提交 `3869da5f67468aacee4e248ef10d4b63245237ab`，源码树 `5caff560f11ba377e11eec0988ee108f8416cfbc`，与主仓候选相同。独立实现 `79b766211cf405d4d8e3f9db110693b26bba7d5e`，树 `1844d6a0a4eeaec3b0777e11ba0a8a327c1b0ac2`。

内核调用方显式选择 RAMFS 或已挂载的 FAT32 DATA 打开绝对路径，按偏移读取并关闭。内容是打开时的有界只读快照，不随文件修改；句柄受所有者和代次约束。没有用户态访问、通用 POSIX 句柄、根卷切换或写入接口。仍未完成 S3-VFS 或 3A-3 验收。

2026-12-23，Linux 容器、Rust 1.85.1、Clang/LLD 19.1.7、QEMU TCG。集成树干净 `make --jobserver-style=pipe -j2 all check iso live-usb` 与标准双固件 smoke 通过；另在单独临时检出用外部夹具验证两个后端和读出错，不将夹具编进主仓。原版 smoke 的主动写回磁盘与零写入专项临时盘相互独立。

独立审查：60,000 步宿主测试、默认和三种后端裁剪、双固件标准 smoke、6 次启动 444 断言（含后端停止、回收和读故障）。临时盘零写入或刷盘且摘要相同。完整日志含开发注册器配对错误、并行 Make 争用的失败及复测。见 [独立复验报告](independent-report.md)。

集成树的专用夹具复测同样为双固件 6 次启动、444 项断言，覆盖 Live RAMFS、合成 S2 独立硬盘启动后的 FAT32 DATA 和受控文件体读取故障；各 6 个临时盘无写入、无刷盘，摘要相同。见 `integration.tar.xz` 及实际帧。复现从干净测试检出按顺序运行 `python3 -B instrument.py client.inc`（脚本和片段路径指向解包目录）、`make all iso`、`python3 -B guest.py build <新输出目录>`。
