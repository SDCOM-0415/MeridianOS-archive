# 阶段 2 磁盘管理器：分区、格式化、挂载与安全回归

日期：2026-12-21（UTC+08:00）。主仓提交 `c1774abcaa1194cc9b6b04ec4221b5a46758db89`，测试树 `13e391b0acb33b0873f2cd8f24096542974e99f6`（本地 `bb07a54f3da8daa3c6d2a1277f9d1ff8bd51563c`）。Debian 13 自有容器，QEMU 10.0.13 q35/TCG（无 KVM），SeaBIOS 1.16.3 和 OVMF 2025.02。仅使用 256 MiB 稀疏文件磁盘，不接宿主块设备。无 Codespaces、日常 CI、Release 或 tag。

- SeaBIOS + PS/2 + SATA，OVMF + COM1 + transitional Virtio：两条路径各创建两个受管主分区，验证默认返回不进行格式化，二次确认后只格式化第一分区。挂载并写文件，冷启动后重新挂载读回；卸载后双重确认删除第一个分区，第二个分区表项、其余磁盘及 Live ISO 保持不变。图片是实际 QEMU 显存。
- `make -j4 all check iso live-usb` 与 `make smoke`。保留阶段 1 带标记 Virtio 演示、其他磁盘打开管理器；同一镜像验证两条启动链。
- 宿主验证：22 项存储/故障/布局与 `fsck.fat -n`；11 组挂载、双 TTY、编辑互斥及 RAMFS/FAT32 保持；三语界面、键盘/串口、两次确认、FAT32 裁剪、过期快照及非目标盘保护。第一次挂载测例的链接错误来自旧宿主桩未提供新增 TTY 时钟接口；补齐宿主桩后通过。第一次 UEFI 全盘扫描的 15 秒宿主等待不够，延长 180 秒后同流程通过。第一次 smoke 中 UEFI 有第二个只读用途的固件介质，修正选择分支保留标记盘特定诊断；失败日志也在包内。
- 写入限系统建立的 MBR 数据盘（最多四个固定 62 MiB 主分区），只快速格式化 FAT32；删除表项和快格都不是安全擦除。GPT/外部分区仅查看，不修改启动区和其他盘。一次一个共享 Shell 根挂载，不是完整 VFS。

复跑：

```sh
make -j4 all check iso live-usb
make smoke
TOOLS="$(make -s tools-dir)"
T=/path/to/archive/test_disk_manager.py
python3 "$T" --build build --tools "$TOOLS" --out /tmp/disk-sata --firmware bios --bus sata --input ps2
python3 "$T" --build build --tools "$TOOLS" --out /tmp/disk-virtio --firmware uefi --bus virtio --input serial
```

`test_install_menu.py` 是测试本地 QEMU 访问与输入辅助，和上一个脚本放同目录。测试包内还有带具体启动参数的串口、宿主回归命令和 C/Rust 测例。未实测 VMware 或真机写盘。
