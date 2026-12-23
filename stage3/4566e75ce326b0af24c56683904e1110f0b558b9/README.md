# Meridian OS 3A-3：显式 PARTUUID 普通文件快照合同

- 2026-12-23/24 UTC+08，固定工具容器，QEMU TCG。正式父 `976d4b9991ec1f09f1c913e89ca1fdbc288d0bf9`，树 `38b22cf4cee52831d210ab2b330d8d74d8cbf210`。候选精确 SHA、树、父见 `source.txt`。
- 仅 `open_ext4_partuuid` 的 C 结果边界：零初始化 provider 栈输出，同时收到现有 GPT/文件系统成功后，在复制前再次检查非零且不超过 1024 字节、mode 无类型/特殊位并含 other+r。provider 错报成功时返回原 `OS_VFS_IO` 并不发句柄、不消耗代次；有效 UID/GID/mode 原样，既有原始错误码和类型不变。不改 raw ext4、目录、共享验证、绑定/根、执行、用户 ABI、介质路径和读取范围，也不是已存在越权或授权机制。
- 默认和 `EXT4_PROBE=0` 从新目录使用固定校验工具缓存分别执行 `make -j2 --jobserver-style=pipe BUILD=... all check iso usb`。默认普通/Live PE 477696/1020928 B，未改变旧容量级别，距 BIOS Live 原上限 1031680 B 仍余 10752 B；裁剪 448000/961536 B。外置探针 479232/1024000 B。原 `EARLY_RUN=0`、`EXT4_RUN_SAMPLE=0` 不改。
- 外部宿主测试自实际 C 文件抽取原文（不改写）并链接 Rust VFS 与模块注册对象，使用现有可选 provider 最小前缀和模拟返回。ASan/UBSan 下 24 次真实打开：允许模式、1/1024 边界、原 UID/GID 和 owner/stale，拒错报空/超限/权限/未初始化以及旧格式/分区错误映射，失败打开清零，且下一有效 token 连续。首轮整编宿主适配器时 ASan 引用了不相关符号因而链接失败，未改产品并留原脚本及日志。
- 仅用外置 `mke2fs`/`debugfs`/只读 `e2fsck -fn` 的独立 GPT 普通文本盘。未挂载原系统，未起根或 ELF。两固件实际分别 Virtio/AHCI：按指定公开普通文本读到正确 0644/0004、70234/80000 与原 bytes；0600、特殊位、超过 1024、缺文件、缺分区维持原错误且无打开结果，旧 owner 检查仍有效。每例记录实图、串口与 QMP，ISO 和资料盘在启动至关机命令前的查询窗口内零写/零 flush，两个完整摘要在整个进程前后不变。
- 双固件精确默认 stock 含官方试验盘写后恢复，不纳入零写；四组原版 Live ISO/USB 另验证零写与 SHA 不变。无真机、生产根、用户态/VFS 通用权限及目录格式验证。本增量不勾整项。
