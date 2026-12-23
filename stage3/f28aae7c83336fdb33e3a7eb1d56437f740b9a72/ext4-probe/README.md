# 阶段 3A-3：按 PARTUUID 只读检查受限 ext4 根目录

- 主仓候选：`f28aae7c83336fdb33e3a7eb1d56437f740b9a72`
- 实际回归源码：本地 `014d6119a499af975a50aedbda0c702544b7ef12`、树 `ead460825c9e695834d511f1ed806893fd759f33`。主仓候选与该树逐项匹配。
- 独立实现：`c645ec2eab9e0febf8427355023189603029c825`，窄终端输出修正并重新验证所用的提交 `3f1a6f48cb3029f03cc12b22b8db8331cd412dd8`、树 `ea168460dc9a7fcc76e6908d74656cacf8ab27f3`。独立矩阵不是在集成树的二进制上运行。

## 集成树回归

Rust 1.85.1 / Clang、LLD 19.1.7 / QEMU TCG（无 KVM）。从干净检出用 `make --jobserver-style=pipe -j3 all check iso live-usb` 构建，分别运行 UEFI GOP 和 Legacy BIOS VBE 的开机、复位、内核及 TTY smoke。

另仅用临时文件盘，逐一验证两种固件下的 Virtio 和 AHCI 卷、重复卷 UUID、脏卷，共 8 次 Live 启动、14 次临时盘接入。QMP 均观测到 0 写入请求、0 写入字节、0 刷盘，前后整盘摘要相同；这不包括普通 smoke 的独立写回测试盘。系统仍使用 RAMFS；样本盘的 UID=70234、GID=80000、mode=0750 是盘上记录，不代表已执行访问权限。

`pre-doc-sync-integration.tar.xz` 包含证据日志、复现脚本、QMP 统计、截图、构建记录和首次夹具启动早于 ISO 完成的失败记录。单列 PNG 是未编辑的 QEMU 实帧。独立报告内另有配置裁剪、宿主测试和更完整的格式拒绝矩阵。

## 范围

仅检查严格白名单内的干净单块组、无日志 ext4 根目录记录；不挂载、不读子文件、不改盘、不做日志恢复或根卷切换。没有完成 VFS、持久登录权限或 3A-3 验收。

最终独立复验：30/30 定向启动、52 个临时盘接入零写入/刷盘且整盘摘要相同、72 张 QEMU 实帧；另有双固件标准 smoke、三个构建配置、394 个宿主检查和 5 个 ABI 检查。前序 56 次测试及开发失败记录也保留。见 [独立复验报告](independent-report.md) 和 `ext4-probe-validation.tar.gz`。

最终合入保留主仓新增的 README / BUILD / COMMIT 文档拆分。与上面 8 次回归用树相比仅四份 Markdown 文件发生变化。最终树另行干净构建、双固件 smoke 及 4 次正反例（Virtio 和重复 UUID，各 BIOS/UEFI）通过，8 个临时盘挂接零写入/刷盘且摘要不变，见 `final-tree-validation.tar.xz`。实际帧另列了集成回归中的样例。
