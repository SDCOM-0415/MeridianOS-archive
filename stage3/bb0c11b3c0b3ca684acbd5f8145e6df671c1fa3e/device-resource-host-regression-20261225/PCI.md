# S3-DEV：PCI 预留失败与缓存行（仅宿主回归）

2026-12-25 UTC，Linux x86-64 隔离容器；主仓 `bb0c11b3c0b3ca684acbd5f8145e6df671c1fa3e`，tree `044a13a93659e094ff9d7984d0dce35bf44309e4`。GCC 14.2.0（C ASan/UBSan，未启用 LSan），rustc 1.85.1（原版 Rust 对象，未插桩），单任务。无客机、无屏幕。

执行：`bash check.sh /path/to/clean-source /tmp/new-output-dir`（本地宿主夹具，本记录不含脚本）。Rust 编译参数 `--edition=2021 --crate-type=lib --emit=obj -C panic=abort -C opt-level=2`；C 使用 `-std=c17 -O2 -fsanitize=address,undefined -DOS_AHCI=1 -DOS_SHELL_TOOLS=1`，分别设置 `OS_AHCI_STATE_DIAG=0/1`，各运行 `map / window / busy / full`。未改主仓。

- 实际代码：`os_ahci_probe_v1` → 内部 `controller` → `os_pci_io_acquire_v1` → Rust `src/kernel/pci_io.rs` 和 C `src/arch/x86_64/pci_io.c`。同时调用 `shell_tools.c` 的 `print_pci_tree` 行渲染及启用时的 `os_ahci_report_v1`；不是完整 Shell 会话。
- 替代项：只用内存内合成 PCI 描述、配置读值、拓扑、准入/映射布尔结果、抢占计数、TTY 缓冲。驱动入口只走绑定前拒绝，未建立实际映射。命令写、时钟及 DMA 接口若触发就立即终止；不链接真实硬件访问后端，不访问设备、磁盘、网络或中断。
- 结果：诊断关/开 × 无法映射、窗口不适用、范围已预留、16 槽已满，8/8 通过。累计 160 次真实探测回调拒绝，16,384 次合成包装器映射失败后重试，2,048 轮 16 槽全满/换代/释放，344 行缓存逐字核对且渲染没有新配置读取或映射。独立使用合成成功映射结果检查扩窗冲突及映射失败保留原页、再试成功；两项已绑定 PIO/MMIO 占两槽，另 14 槽可复用。
- 解释：未绑定预留正确撤销；已绑定项在停用后仍保留至重启是现行契约，不是泄漏。连续预绑定失败复用同一未占用控制器槽，诊断最后一项为 `not-surveyed`，此前未保留的项为 `unobserved`；只代表缓存记录，不能推出未尝试、无盘或已解绑。未测试真实设备、成功驱动起停、页表、动态解绑或 DMA 回收。不据此勾选 S3-DEV。
- 首轮宿主编译失败：`fatal error: os_build_version.h: No such file or directory`。补齐夹具的 dev 版本头后通过；未改产品代码。首轮原日志 SHA256 `27ae08123563d42d8b24cfa8ac8039b101c22b164e6760b1e85e7d206b83796e`，复测原日志 SHA256 `a2ce9e8dde6e5369f5d9fbb6e9612cee1dc70394ed782ac40b9d2ce26fb7fd5d`。

关键输出：

```
PASS diag=0 mode=map refused=20 retries=2048 full-refill=256 guard=37287/37287 cached-rows=43 bound=2 free=14
PASS diag=1 mode=full refused=20 retries=2048 full-refill=256 guard=37279/37279 cached-rows=43 bound=2 free=14
```
