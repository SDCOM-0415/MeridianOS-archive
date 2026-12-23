# 阶段 3A-2：受控的单次 Ring 3 早期 ELF 执行

主仓提交 `c229ec3f5713597c43653fb5f461c51f1f978436`；等同于实际测试的本地提交 `bfddd361e12a19f4185cff5a7d9ee5631403ee93`、树 `e977faff6a77b4c436327c028280ab275c29c849`。保留主仓新的 README / BUILD / COMMIT 文档拆分。最终合入前同一代码另有本地提交 `7269fcfb3e300dcb64513f788ad0e1fa5bf77d54`，两者仅四份 Markdown 不同。

最终树从干净检出执行 `make --jobserver-style=pipe -j2 BUILD=build/run EARLY_RUN=1 all check iso live-usb`。用 QEMU TCG 分别从 SeaBIOS 和 OVMF 的 Live ISO 启动，实际观测到内置 ELF 在 CPL3 退出 42，回到 TTY 可继续运行 sched/mem/shutdown。两链均核对返回内核页表、临时用户门关闭、TSS.RSP0 清零；日志、QMP 结果及截图在 `final-tree-validation.tar.xz`。

合入前的集成树也通过默认开关状态的干净构建与双固件 smoke，映像未链接早期执行入口；记录见 `pre-doc-sync-integration.tar.xz`。独立实现 `fc82cda2f090cc619de9d79540f3d8edc7fba27b`（树 `86dee30dbdcf4157b07b0833a1bed997ee41cd74`）的默认、执行和不含 ELF 三配置与 30 次双固件实测见 [独立复验报告](independent-report.md) 和 `ring3-exit-validation.tar.gz`。包括成功退出、受控异常、PIT 超时、无 NX 安全跳过以及帧清零、栈保护和恢复检查。

默认关闭；只支持一次自带可信样本。临时退出门不是正式 syscall ABI，尚未实现通用进程管理、跨进程隔离或 IPC，也未完成 3A-2 验收。
