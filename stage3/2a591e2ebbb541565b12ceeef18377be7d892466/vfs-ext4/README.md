# 阶段 3A-3：按显式 PARTUUID 获取 ext4 只读 VFS 快照

主仓候选 `2a591e2ebbb541565b12ceeef18377be7d892466` 和实际受测的本地提交 `ec08b6acdc0fbfbaafd2b648d9c80f6d37c65527` 使用相同的完整源码树 `b8a23feba59e0403d79d07f99bca96df39ba78fa`。

内核可信调用方必须显式传入 GPT PARTUUID 和绝对路径。分区身份复核、受限 ext4 公开路径检查和读取全部通过后才颁发普通只读快照句柄；失败清零，无同名 RAMFS 回退。可选表尾保留旧 ABI 与命名空间；裁掉 ext4 时入口为空。未开放 Shell 或用户服务，不挂载任何卷或切换真实根，不改写磁盘。

2026-12-23；Linux 容器；QEMU TCG；Rust 1.85.1 和 Clang/LLD 19.1.7。默认与裁剪干净构建、SeaBIOS 和 OVMF 原版 smoke、18 次夹具启动 540 项断言、90,000 次宿主回归通过。22 个临时盘挂接实测零写入和刷盘，整盘摘要不变。读故障触发控制器隔离时，后置 GPT 复核以 UNVERIFIED 拒绝；保留原夹具预期差异及双固件复验，不把它列为成功读取。

见[独立复验报告](independent-report.md)、审计、真实 QEMU 截图及完整证据包，包含早期失败记录。S3-VFS 和 3A 均未完成验收。
