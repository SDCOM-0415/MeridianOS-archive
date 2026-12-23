# Meridian OS 3A-3：RAMFS 条件删除和重读通知

- 正式父：`e598f1fbfeb4cb52e39ccdd070809e97bc039864`，tree `114a00b7763498eb1717f2a2490ed9ef0a7e36c2`。精确独立候选与父见 source.txt。执行于 2026-12-23 UTC+08，容器内固定 Rust/Clang/OVMF/SeaBIOS，QEMU 10.0.13，TCG，无真机/KVM。
- `RAMFS_DELETE_NOTIFY=0` 默认不链接新入口逻辑，v1 可选尾指针为空。开启依赖原 RAMFS 和 RAMFS 通知；只接受可信内核显式的规范文件路径和身份、版本同锁核验，不涉及目录、递归、DATA、外盘、根切换、权限、用户态、执行。成功退休旧标识，只发一个精确或直属父重读提示。失败不动两端、不耗身份/版本、不通知；旧 Shell rm、旧 VFS 快照和现有通知语义不变。不是新增通用监听或 S3-VFS 完成。
- 默认、开启、开启且 `RAMFS_RENAME=0` 均从空目标目录执行 `make -j2 --jobserver-style=pipe BUILD=... all check iso usb`。分别为普通 PE 477696 / 478720 / 476672 B，Live PE 1020928 / 1022976 / 1018368 B。旧 BIOS Live 1031680 B 上限不动；默认余 10752 B，与父整体尺寸和所有节的尺寸一致，PE/节摘要不是同一个。开启余 8704 B；测试专用探针 1027072 B，余 4608 B。链接符号及媒体 SHA-256 同包。
- Host ASan/UBSan 的 10 组通过，涵盖真实 Rust VFS/RAMFS/事件对象（固定调度和 provider 传接桩）、旧票因写入/删后重建失配、有效票、第二终端编辑占用、错路径/目录/缺失、无 DATA 调用、精确事件和直属父事件、原 Shell rm 静默、旧文件/目录快照保留。
- 两种配置的原版官方 `make smoke-bios`/`make smoke-uefi` 共四组，走冷启/reset 和官方指定试验盘往返写；不把它们算零写。两种配置原版 Live ISO/USB x 两固件共八组，另用两固件外置 ISO 夹具真实调用 VFS 模块 API 两组；后十组从启动开始 QMP 验 boot/临时盘写请求、字节、flush 均 0，整盘 SHA 前后相同。真实帧由 QMP PPM 截图无损保存 PNG。
- 首次夹具编译失败（使用不存在的旧只读标志拼写），完整首轮 patch/日志与修正后结果均保留；产品源未改，测试未回写主仓。复现脚本不使用远程 CI。没有验证用户态、持久卷、真机、多核或通用权限订阅。
