# 安装器继承进入时语言的验收

- 日期：2026-12-21（北京时间）。主仓 [c164d824ed73bf9b4eb6896bbbd4805f64592f0b](https://github.com/KSL-SERVER/MeridianOS/commit/c164d824ed73bf9b4eb6896bbbd4805f64592f0b)，对照基线 `07669ac5276adff705425ee24c05357bc333577a`。实际本地编译提交 `6bb6a22d8c1b50ba99c982721b0ddc1309e1210c` 与发布提交树完全相同。
- 环境：自己的 Debian 13 x86-64 容器，QEMU 10.0.13 q35/TCG、SeaBIOS 和 OVMF。Rust 1.85.1、Clang/LLD 19.1.7，固定编译与测试工具 `1e0f8af18dbf9bf11da62aa5f7c1f7ce18d38eda`；见 [环境记录](environment.log)。
- 新版 [SeaBIOS / ISO / 64 MiB 简中](bios-cn.log)、[OVMF / ISO / 128 MiB 繁中](uefi-tw.log)、[OVMF / USB / 64 MiB 英文](uefi-en.log) 全部通过。每次从 Live 内先设置语言再进入向导，在另一个 TTY 切换全局语言，向导的选盘、取消、进度、成功提示仍使用旧快照。取消与成功前均未写入目标设置；未选盘及源介质的 SHA-256 不变。成功后直接检查目标设置记录，再拆掉 Live 介质和未选盘，用全新的固件变量分别冷启动两次；`env`、`help` 在首次启动已使用预期语言。
- 截图：[BIOS 简中首次启动](bios-cn/first-cold-boot-installed-default.png) · [UEFI 繁中向导](uefi-tw/live-selection-entry-language-confirm.png) · [UEFI 繁中首次启动](uefi-tw/first-cold-boot-installed-default.png) · [UEFI 英文首次启动](uefi-en/first-cold-boot-installed-default.png)。各目录保存实际串口记录；截图来自 QEMU QMP。
- 对照代码：旧版本 [进入向导后受另一个 TTY 影响](baseline/baseline-bios.log)，并且 [从繁中 Live 安装后冷启动错误回落到英文](baseline/baseline-persistence.log)。这些是基线复现，不是新版失败。
- `make -j4 all check iso live-usb`、[双固件 make smoke](smoke.log) 通过。[宿主测试](host/host-tests.log) 覆盖旧接口、三种语言 ID、非法 ID、缺少写入能力、准备/写入/提交失败时拒绝报告成功。[完整日志包](logs.tar.gz) 包含 QEMU 命令、串口、构建及裁剪边界测试，不含磁盘或构建产物、缓存、凭据。

## 复跑

先执行 `make tools`、`make -j4 all check iso live-usb` 和 `make smoke`。按主仓阶段手册配置 QEMU/固件，示例：

```sh
python3 -B /path/to/test_installer_language.py --build build --tools "$(make -s tools-dir)" --out /tmp/bios-cn --firmware bios --size 64 --language zh-CN
python3 -B /path/to/test_installer_language.py --build build --tools "$(make -s tools-dir)" --out /tmp/uefi-tw --firmware uefi --size 128 --language zh-TW
python3 -B /path/to/test_installer_language.py --build build --tools "$(make -s tools-dir)" --out /tmp/uefi-en --firmware uefi --media usb --size 64 --language en
```

只验证受支持的临时 virtio 空盘，不代表已测试真机或 KVM。未发版、未推标签、未手动运行日常 CI。
