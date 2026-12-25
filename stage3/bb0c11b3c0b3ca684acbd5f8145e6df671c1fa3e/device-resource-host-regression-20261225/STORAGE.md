# S3-DEV / S3-MOD：内置存储服务的启动失败和借还（仅宿主回归）

2026-12-25 UTC，Linux x86-64 隔离容器；主仓 `bb0c11b3c0b3ca684acbd5f8145e6df671c1fa3e`，tree `044a13a93659e094ff9d7984d0dce35bf44309e4`。GCC 14.2.0（C ASan/UBSan，未启用 LSan），rustc 1.85.1（原版 Rust 对象，未插桩），单任务。无客机、无屏幕。

执行：`bash storage-check.sh /path/to/clean-source /tmp/new-output-dir`（本地宿主夹具，本记录不含脚本）。`rustc --edition=2021 --crate-type=lib --emit=obj -C panic=abort -C opt-level=2 --cfg os_module_stop_diag`，C 以 `-std=c17 -O2 -fsanitize=address,undefined` 编译。启用 `OS_MODULE_STOP_DIAG=1 OS_SHELL_TOOLS=1 OS_AHCI=1`，本组关闭 Locale、RAMFS、FAT32 和安装器。分两次独立进程传入存储未就绪和就绪。

- 实际代码：`src/kernel/module.rs` 和 `src/kernel/module_services.c` 原有的内置模块启动、存储初始化、查询包装器、停止快照、借用、释放与启停判断。合成项：控制台初始化成功、设备发现结果及两个只返回元数据或错误的后端；未运行 PCI、存储驱动、设备命令、挂载、DMA 或中断，不测试真实磁盘、控制台和 Live 安装器策略。
- 未就绪时可选存储启动失败，随后重试 256 次均失败；`os_storage_geometry_v1`、`os_storage_partuuid_v1` 只返回失败和清空结果，后端调用 0 次。未把失败模块当成活动模块。
- 就绪时 256 轮，分别在已借 0、32、31 项时调用上述两个查询，交替让后端返回成功和正常失败。共 1,536 次查询，其中 512 次因引用已满被拒，其余 1,024 次均在后端内确认只多一条临时引用，返回时恢复原数；每轮最终为 0。存储即使无借用也按 `PINNED` 拒停，不能据此推断有泄漏。
- 两组共 512 次复核：工具模块有借用时拒停，归还后可正常停止再启动。未发现应回收而未回收的引用，不改变能力或生命周期。无硬件联动解绑、并发热插拔、动态卸载或跨固件结论，S3-DEV / S3-MOD 均未据此结项。

原日志 SHA256 `5d65809f33e108cdb7f2db29ec2a6f7ae581ee98e3aaba5bb3c8da5fd3132415`。关键输出：

```
PASS absent rounds=256 providers=0 storage-refs=0 tools-stop/restart=256
PASS ready rounds=256 providers=1024 storage-refs=0 tools-stop/restart=256
```
