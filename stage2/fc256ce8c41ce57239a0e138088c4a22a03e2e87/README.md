# 阶段 2 FAT32 / Shell 合并验证索引

- 日期：2026-12-21（UTC+8）。GitHub 主仓最终 `main`：[`fc256ce8c41ce57239a0e138088c4a22a03e2e87`](https://github.com/SDCOM-0415/MeridianOS/commit/fc256ce8c41ce57239a0e138088c4a22a03e2e87)。
- [完整构建、双固件启动、安装、冷启动持久化的截图与串口日志](../1d65759865a8036a37132a0e362773a30e1bce57/README.md)。代码测试后合并了维护者对阶段 2、3 里程碑的说明，且只变更 README、AGENTS 与 docs；比较已测试的源码提交，构建配置、引导器、内核、Rust 文件系统与 CI 工作流均无差异。通用 S2-MOD 注册和 USB 未验，阶段 2 整体保持未关闭。
- 补充保护测试：[结果](final-negative.log)、[SeaBIOS 截图](bios-fat32-unsupported-fallback.png)、[OVMF 截图](uefi-fat32-unsupported-fallback.png)。同一代码树 `5ab7313671f46608f41833804d8377541e5fd6c5` 的独立构建 ISO（SHA-256 `9c5480d554dc4af23a0346270f1ffef0e267ca9406c9e01cf1bd893909317915`），QEMU q35/TCG、隔离 128 MiB 测试盘。Legacy 修改 MBR 令 DATA 与启动分区重叠；UEFI 使用校验正确但 DATA 起始超出约定的 GPT。两者均拒绝挂载 DATA，仍启动到 Shell，RAMFS 操作不改动磁盘。
- [首轮补测记录](integrated-qemu-v2.log)：原本仅翻转备用 GPT 的 CRC，OVMF 用主表自动修回；该输入没有以损坏状态进入系统，测试超时不计通过。最终改用两份校验正确但范围不匹配的 GPT 验证拒绝逻辑。
- 复现：在源码目录完成 `make all iso` 后，从本目录取 `data-persistence-qemu.py`、`install_data_qemu.py`，并将上方完整证据目录和 `$(make -s tools-dir)` 加入 `PYTHONPATH`。运行 `python3 -B data-persistence-qemu.py build/MeridianOS-x86_64.iso ./extra-partition-tests`，输出目录用于创建一次性镜像。
