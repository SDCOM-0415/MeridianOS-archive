# Meridian OS 阶段 2：交互安装向导验收

- 日期：2026-12-21。精确源码：`0cf5568f6695b43f26308aa64739f5a1e60977f3`。安装后端与向导合并至主代理检出后另起验收分支；没有使用 Codespaces、真机、真实磁盘或主机块设备。
- 使用 QEMU 10.0.13，TCG（容器无 KVM），q35，SeaBIOS / OVMF。启动 ISO 与 USB 镜像以只读方式接入，安装目标和旁盘均是 Python 临时目录中显式生成的可丢弃普通文件。
- 构建：`make -j4 all check iso live-usb`。`make -j2 smoke` 的两种固件原有裸盘和测试盘回归通过。镜像 SHA-256 见 `media-sha256.log`。

## 复跑命令

在主仓根目录，已安装项目规定的工具链、QEMU、两种固件和 Pillow：

```sh
make -j4 all check iso live-usb
build_tools=$(make -s tools-dir)
python3 -B /path/to/wizard_qemu.py --build build --tools "$build_tools" \
  --firmware bios --media iso --size 64 --out /tmp/wizard-bios
python3 -B /path/to/wizard_qemu.py --build build --tools "$build_tools" \
  --firmware uefi --media usb --size 128 --out /tmp/wizard-uefi
python3 -B /path/to/wizard_qemu.py --build build --tools "$build_tools" \
  --firmware bios --case legacy --out /tmp/wizard-marked
python3 -B /path/to/wizard_qemu.py --build build --tools "$build_tools" \
  --firmware bios --case negative --out /tmp/wizard-limits
```

每项包括无盘提示、编号和容量、三语、选第二盘、两次确认、取消及拒绝错盘和带 Tab 的确认。介质与旁盘在安装前后比对整盘 SHA-256。64 MiB 安装后仅 RAMFS；128 MiB 独立 FAT32 DATA。安装后移除原始介质和旁盘，仅以新安装磁盘启动，再验证非 Live 时拒绝打开安装器。镜像有效性验证含 MBR 或双份 GPT 校验、安装签名与内部记录；未要求在目标盘上预写标记。脚本单独检查全盘最后扇区仅 1 处数据的磁盘、只读盘、不支持尺寸，均不改目标。第五个 Virtio 设备触发容量保护，不对任何磁盘写入。历史自动化仍识别只提供给自动化的标记路径，正常向导不接受这种已标记的盘。

最初在旧基线打开验收分支时与已经修复的 Rust 链接依赖不一致，故其构建失败。后改为合入终端修复后的确切源码重建。第一次独立启动探针虽然已读出正确 TTY、文件系统和版本，但脚本错误地要求旧的 `development` 字样，现行版本输出 `dev`。保留初次运行的失败输出；改成匹配 TTY ABI 的正确断言后重新用空白新镜像验收。最终以 `*-v2-summary.log`、对应截图和双串口为准。
