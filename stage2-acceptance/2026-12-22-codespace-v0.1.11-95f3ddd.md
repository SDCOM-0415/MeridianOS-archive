# v0.1.11 Codespace 独立验收（构建镜像直测）

- 日期：2026-12-22 23:35–23:52 CST
- 对象：GitHub Release v0.1.11 已构建镜像 MeridianOS-v0.1.11-x86_64.iso（19388416 字节），未重新构建源码
- 主仓 HEAD：95f3ddd（含滚屏闪烁修复 11fa9ea）
- 环境：GitHub Codespaces psychic-giggle-qrww9xwqqqv2wvx，root（sudo -i），QEMU q35 accel=kvm -cpu host -m 512，monitor screendump 截图，串口 socket 输入/日志
- 结论：通过（静态截图范围，见未覆盖）

## 结果

- ISO 校验：sha256sum -c OK，大小与 Release 一致；/dev/kvm root 可读写。
- Legacy BIOS（SeaBIOS，1024x768）与 UEFI（OVMF pflash，1280x800 GOP）冷启动均到达 TTY1 Shell 提示符 `TTY1 OS:/>`。
- 版本：串口日志 `MeridianOS v0.1.11 booting...`，version 命令 `MeridianOS v0.1.11 (TTY ABI v1)`；帧缓冲 banner 为 `Meridian OS | TTY1`，不带版本号。
- 滚屏重点测试：两种固件下各连续执行 help 8 次（远超两屏滚动），逐字发送并等提示符返回；滚动结束后截图画面完整、无残影、无花屏、无丢行，最后一行完整，提示符与光标位于底部正确位置。
- 基本回归（两种固件）：help 正常；ls 输出 (empty)；pwd 输出 /；shutdown 后 QEMU 自行退出（退出码 0）。
- 测试后 Codespace 已 Stop，未删除；仓库 git status 干净，未改代码、未推送、未打 tag。

## 过程说明

- Shell 无 echo 命令（Unknown command）；快速串口连发时截图出现一行残缺命令回显交错，该轮不作结论，改逐字发送重测后正常。

## 未覆盖

- 静态截图只能证明滚动结束后的帧缓冲画面正常，无法直接证明滚动过程中的瞬时闪烁完全不存在；闪烁的最终确认需真机/VMware 动态观察。
- 未测安装、升级、磁盘管理、网络等功能；本次为构建镜像启动与滚屏专项验收。

## 产物

Codespace 内 /workspaces/test-v011/：串口日志 legacy2-serial.log、uefi2-serial.log，汇总 test2.log；截图 legacy2-*.png / uefi2-*.png（含 scroll-help）及 .ppm 原始 screendump；ISO、SHA256SUMS 与测试脚本同目录。截图未导出到本仓库。
