# S2-INST-2 / S2-INST-3：Live USB 验收

- 时间：2026-12-21（UTC+8），Linux x86-64 本地容器，QEMU 10.0.13，q35、TCG、256 MiB、1 vCPU、无网卡，USB 控制器为 qemu-xhci。固件采用 OVMF 与 SeaBIOS 1.16.3（Debian 1.16.3-2），未使用 Codespaces、KVM 或真机，未接入宿主磁盘/USB 设备。
- 被测镜像：主仓 `ae57c61cff2ddf7b5c99245090ff6898bc1d27b8` 对应源码（基于 `de6903b4ad684fdcbd1fdd515356943f53bf851d`，测试时为工作区构建）的 64 MiB 产物；镜像 SHA-256 `3bab09bf7b2acf290ed6daf27602cda2bbce78f36ed921af87412db32b1edb60`，BIOS 与 EFI 路径共用 Live EFI（SHA-256 `dbb926779d2dc69cdfb8dd3a685f098036db6a36db64375644408a8cf669f74f`）。上方 SHA 为源码集成提交；后续文档变更不影响本测试镜像。
- 原始磁盘镜像只读挂在 QEMU `usb-storage`，不是 ISO、CD 或 IDE 磁盘。QMP 的设备清单、读写量见 `*-block*.json`；完整启动命令见 `*-launch.txt`。
- 正向安装写盘对象仅为脚本在临时目录自建的 128 MiB 虚拟 virtio-blk 磁盘（LBA 34 包含 `MERIDIAN_INSTALL_DATA_TARGET_V1`），不传宿主设备路径或凭据。验证后临时磁盘、OVMF 变量和 ESP 提取件不归档。

## 从主仓根目录复跑

设 `CHECK` 为归档中含 `live_usb_qemu.py` 的目录，需安装 Python 3.12、Pillow、QEMU、SeaBIOS、OVMF、mtools 和 dosfstools，依主仓文档准备构建工具。需指定尚不存在的验收输出目录。

```sh
set -e
make live-usb
export PYTHONPATH="$PWD/$(make -s tools-dir):${PYTHONPATH:-}"
for fw in bios uefi; do
  python3 -B -u "$CHECK/live_usb_qemu.py" --firmware "$fw" --controller xhci \
    --image build/MeridianOS-x86_64-usb.img --out "verified-$fw" >"verified-$fw.log" 2>&1
done
```

实跑双固件分别并行启动。辅助布局检查见 `integrated-layout.log`：MBR 带活动标志 `0x80`，类型 `0xef`，ESP 位于 LBA 2048 至 131071；FAT32 区域用 `fsck.fat -n` 检查。BIOS 引导的 LBA 33 和 mtools 从 ESP 读取的 `EFI/BOOT/BOOTX64.EFI` 都逐字节匹配同一 Live EFI。

## 每固件独立检查

1. 无目标盘、无 CD，USB 唯一启动介质。到真实 VGA 扫描画面与 Shell；COM1 输入 `tty`，QMP 注入实际 PS/2 按键执行 `help`、Alt+F2 切 VT2 继续命令、再 Alt+F1 返回 VT1；COM2 独立记录内核就绪。无目标盘时拒绝安装且 RAMFS 仍可运行。
2. 接入无标记的空白 virtio 测试盘，`install` 和显式目标均拒绝；整盘及 Live USB 哈希不变。
3. 接入有标记的空白 virtio 测试盘。取消不改整盘；确认后进度从 0% 到 100%，按固件得到 MBR+活动 FAT32 或主备 GPT+ESP，两者均有独立 FAT32 DATA。脚本核对签名、分区位置、GPT CRC 和 BPB 备份。
4. 完全退出 QEMU，重新启动只接安装好的 virtio 盘，不附 USB/CD。到相同的 Shell、FAT32 DATA，并拒绝再次授权安装；只读验证前后整盘不变。
5. 额外负例：以 128 MiB 空白 USB 优先、已安装磁盘第二顺位。两盘必须不变；OVMF 能自动回退，SeaBIOS 若仅尝试启动顺位首个硬盘类设备，会显示无法启动而不会执行 Meridian OS。单独记录实际固件表现，不把 BIOS 自动回退列为已验收能力。

PNG 均由 QMP 从实际帧缓冲截图，转换后逐像素与原始 PPM 比对。未实测真实 USB U 盘、第三方固件或 Secure Boot。这里不把 QEMU 插拔验证替代真机验证。

## 初测问题

- `attempts/invalid-check-bios.log`：使用现有 1 MiB BIOS 启动盘作为后备的预检查，初版脚本错误要求两种固件都自动回退并等待串口提示。SeaBIOS 固件截图明确显示 `Boot failed: not a bootable disk`、`No bootable device`。后来调整脚本区分固件拒绝与操作系统启动问题。
- `attempts/integrated-*-duplicate-dir.log`：同名输出目录已由并行运行占用，第二次启动的宿主脚本主动拒绝覆盖。复验改用全新目录 `verified-*`；该错误与 OS 无关。

## 最终结果（2026-12-21 13:59–14:01 UTC+8）

- **两条固件路径的 Live USB 启动与安装均通过。** SeaBIOS/VBE 1024×768，OVMF/GOP 1280×800。四项必验检查各次独立启动，共八次。
- 非启动空白 USB 的边界检查另各启动一次。OVMF 跳过空白 USB，成功从下顺位 virtio 测试盘启动。SeaBIOS 显示 `Boot failed: not a bootable disk` / `No bootable device` 并保持两盘哈希不变；拔除 USB 后独立起机已在第 4 项通过。未证实 SeaBIOS 自动尝试次级硬盘。
- `verified-*.log` 是宿主结果；同名目录保存独立 COM1/COM2 与 PNG，另外有 launch、QMP 设备与读写统计。推荐截图：`verified-bios/bios-usb-only-tty2.png`、`verified-uefi/uefi-usb-only-tty2.png`、`verified-bios/bios-disk-only-installed.png`、`verified-uefi/uefi-disk-only-installed.png`。两张额外负例截图分别名为 `bios-invalid-fallback-firmware-no-boot.png` 与 `uefi-invalid-fallback-disk-fallback.png`。
