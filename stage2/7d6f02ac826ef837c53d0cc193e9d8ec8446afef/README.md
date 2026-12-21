# 阶段 2 补充：SATA/AHCI 安装与持久化验收

- 日期：2026-12-21（UTC+08:00）。
- GitHub 主仓提交：`7d6f02ac826ef837c53d0cc193e9d8ec8446afef`；测试树：`43ecc6599e121325ae8d4292aed709a40bc511cc`。同一测试树的本地提交为 `1101352d69741a8c7906430382dcd28155fe913a`，因此部分工具日志记本地 SHA。无 tag，系统版本显示 `dev`。
- 运行环境：独立 Debian 13 x86-64 容器，QEMU 10.0.13 q35、TCG（无 /dev/kvm）、SeaBIOS 或 OVMF 4M、256 MiB RAM、单核、仅挂载临时文件镜像。工具版本见 environment.log，实际启动参数见各日志包的 launch.log。未用 Codespaces、未触发日常 CI、未推标签或发布。
- 全新构建目录执行 `make -j4 all check iso live-usb`；`make smoke` 默认双链通过。另在独立构建目录以 `make BUILD=<隔离目录> AHCI=0 all check` 验证裁剪。

## 实测结果

| 项目 | 结果 |
| --- | --- |
| SeaBIOS Legacy 从 ISO 启动，选第二个 SATA 端口安装 10 GiB | 通过；只留下目标盘后两次冷启动，`env` 显示简体中文，`df` 显示 FAT32 DATA，第二次启动重新读出文件 |
| OVMF UEFI 从 ISO 启动，选第二个 SATA 端口安装 10 GiB | 通过；用两份全新 OVMF VARS、只挂目标盘冷启动，繁体中文和文件均保留；验证主/备 GPT CRC 和末 LBA |
| 防误写 | 两条 SATA 流程均验证错误接口的确认词被取消、所选盘关键区域不变、未选盘和 ISO 的 SHA-256 不变；另在 SATA 末字节放数据，拒绝安装且全盘 SHA-256 不变 |
| Virtio 回归 | BIOS、UEFI 的 smoke 和 128 MiB 空盘安装均通过，拔 ISO 后两次冷启动，文件和语言仍在 |
| 主机测试 | 模拟 AHCI DMA/超时/身份/签名和整盘扫描，分区及安装安全路径；外加 Shell 混合清单、模型字符清理及三语确认，见 host/ |

型号测试为 QEMU 提供的 Meridian Test SATA，非真实硬盘样本。VMware、真机、KVM、4Kn、热插拔和 IDE/SCSI/NVMe 没有在本批验收。SATA 当前以 62 MiB 引导和 62 MiB FAT32 DATA 为固定几何，其余区域未分配。

## 复跑

在主仓根目录，QEMU、OVMF 与 Pillow 可用时：

```sh
make -j4 all check iso live-usb
make smoke
TOOLS="$(make -s tools-dir)"
test_script=/path/to/archive/test_ahci_install.py
python3 "$test_script" --build build --tools "$TOOLS" --out /tmp/ahci-bios --firmware bios --size 10240 --language zh-CN --decoy
python3 "$test_script" --build build --tools "$TOOLS" --out /tmp/ahci-uefi --firmware uefi --size 10240 --language zh-TW --decoy
python3 "$test_script" --build build --tools "$TOOLS" --out /tmp/ahci-tail --firmware bios --size 128 --language en --reject-tail
python3 "$test_script" --build build --tools "$TOOLS" --out /tmp/virtio-bios --firmware bios --size 128 --language en --bus virtio
python3 "$test_script" --build build --tools "$TOOLS" --out /tmp/virtio-uefi --firmware uefi --size 128 --language en --bus virtio
```

测试中不连接宿主设备。PNG 来自实际 QMP 显存导出；串口和启动参数见各固件目录与归档。pre-port-fix 包保留早期运行：BIOS 通过，UEFI 已装完但归档目录被过早移动导致脚本找不到第二次冷启动日志；最后一字节拒绝的早期脚本把正常退出误命名为失败截图，均已按最终树复跑。host/shell/run-1.log 的问题是脚本在禁用语言时仍强制编译该组件，修正测试后通过。
