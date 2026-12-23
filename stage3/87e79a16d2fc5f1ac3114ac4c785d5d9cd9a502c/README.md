# 3A-3：同锁的 RAMFS 对象身份、内容版本与字节快照

2026-12-23 UTC，x86-64 容器、QEMU q35/TCG。候选 `117000a512ffaa479954771f4aee82e0c7959fd4`，树 `05aef732d628c218acce5d778509214dd6c5394f`，正式父 `4ae972c3a19181eab27c692b816aaa862e9c7e84`（树 `782da83905a557fd486fbe57590d5bc35983d4eb`）。固定工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。未推送、建 tag、发 Release 或远程 CI。

## 成果与明确边界

单一新增 v1 可选可信内核调用 `capture_ramfs_versioned`，在同一个原 RAMFS 锁下取得当前普通文件的身份、内容版本、长度和全部字节（0–1024）。它按显式 RAMFS 规范绝对路径工作，不走根绑定、挂载或设备。可空的 expected pair 为空就捕获当前值；给定有效 pair 时只捕获仍匹配的对象与版本（缺失/实体已非普通文件也返回 STALE）。失败清空完整有效输出，不截断或留下部分字节；成功也清除尾部/保留字段。两次不同调用不具有联动性；不会把 ID 或版本补给之前已有的 FD 和快照。

每个普通对象的新编号从已有规则取得，其内容版本从 1 开始。写入/追加、编辑保存与 Shell 写入统一核对发布字节和长度，实际改变才递增；等值写/空追加、未改的编辑保存和纯改名不推进版本。以前的通知契约不变（成功等值的 VFS 写仍可通知，失败不通知）。替换改名把源身份和版本一起带到目的路径，旧目标 pair 退休；删除、复制后重建不复用旧 pair。单个版本耗尽拒绝新内容并保留旧字节与草稿，其他对象不受影响、不回绕。仅 volatile RAMFS，没有页缓存、锁、比较后写、映射、权限、执行或用户态，也不触盘，不勾 S3-CACHE/S3-VFS 整项。

## 验证

- `host-second.log`：生产 RAMFS 的空文件、完整 1024 B、不够或过大失败、UTF-8/嵌 NUL/非 UTF-8 字节、等值、编辑保存/丢弃、目录/普通改名、旧快照独立、退休和重建；另宿主隔离副本注入 MAX-1 验证 MAX 只到一次、旧值不复用、失败清空和无部分写、其他文件照常、同一文件可做等值或移动。43,544 和 13,446 条断言含逐字节清零检查。ASan/UBSan 用于宿主 C 测试胶水，不声称 Rust 已插桩。
- `notify.log`：真实 VFS/RAMFS/事件对象下，耗尽且字节改变返回 FULL，通知代次及字节不变；等值的成功写保留旧通知而快照版本仍为 MAX。既有 rename、snapshot、write 和目录通知组继续通过。
- `stock-build.log`、`cut-build.log`、`renamecut-build.log`：最终干净树的默认 `all check iso usb` 和 `SHELL_RAMFS=0` / `RAMFS_RENAME=0` 两种 `all check`。身份版本捕获与改名裁剪独立，关闭整个 RAMFS 移除提供者。未改 BIOS 上限或关闭旧功能来让默认产物过限；默认 Live PE 1,004,032 B，余 27,648 B，比父同树 +3,072 B；临时夹具仍在原限之下。
- `stock-qemu/`：原版默认产品 SeaBIOS/OVMF 官方冷启及 reset（官方 smoke 原定的 Virtio 磁盘写后复原，不是零写证明）。另四组默认 ISO/USB Live 各 10 项 RAMFS/TTY，零写/刷盘并证明介质和试验盘 SHA-256 完整不变。
- `guest-qemu/`：两固件各一个 Live API 专测，经不进主源码的临时 TTY 钩子调用真实 VFS 表，看到版本 1→2、旧目标 STALE、旧 snapshot 保留字节和新目录位置；成功及边界退出均记录串口与图。专测 QMP 与完整哈希均无写/刷盘。
- `host-first.log` 保留宿主首次误把旧 ASCII TTY 当作 UTF-8 输入而失败；切换到本增量实际的 VFS 字节入口后通过，没有因此改变旧 Shell。未验 KVM、真机、SMP、进程或持久卷。见 `reproduce.sh`。
