# noVNC 图形控制台测试

- 日期：2026-12-21 00:00–00:07（UTC+08:00）。
- 主仓：`SDCOM-0415/MeridianOS` 最新 `main`，完整 SHA `bf2dabd0111a1496c3d6a99a25b1cc9f75f1ce6a`，干净检出；未修改主仓。
- 环境：Dot 本地 Debian 13 x86-64 容器，未使用 Codespaces；无 `/dev/kvm`，QEMU 10.0.13，q35 / TCG / 256 MiB / 1 vCPU，OVMF 2025.02，Clang/LLD 19.1.7，NASM 2.16.03，noVNC 1.6.0，websockify 0.12.0，Chromium Headless Shell 156.0.8078.79。
- QEMU、WebSocket 和浏览器调试端口均限回环；测试网卡禁用，固件变量、ESP 和测试盘均为临时副本。浏览器键盘经 noVNC → WebSocket → VNC → 客体 PS/2；串口只输出观测日志，不用来注入键盘。

## 复跑命令

```sh
git checkout --detach bf2dabd0111a1496c3d6a99a25b1cc9f75f1ce6a
make -j4 all CLANG=clang-19 LLD_LINK=lld-link-19 NASM=nasm
# 使用匹配的 OVMF_CODE_4M.fd / OVMF_VARS_4M.fd；复制 build/esp 和 build/virtio-test.img 到临时目录。
# 从 qemu-command.log 取实际启动命令，按本机安装路径调整。
websockify --verbose --web=/usr/share/novnc 127.0.0.1:6090 127.0.0.1:5910
# Chromium 打开：
# http://127.0.0.1:6090/vnc.html?autoconnect=1&resize=off
# 输入 help，确认回显后按 Enter，再按 Alt+F2、Alt+F1。
```

## 初次尝试与限制

- 标准 Chromium 无法在容器中建立进程锁所用的 socket（`Operation not permitted`），该次未验浏览器交互；改用 Chromium Headless Shell。该次未挂载合成 virtio 测试盘，因此日志中的 virtio 缺设备提示是预期配置差异。
- 中间尝试已建立 WebSocket 并取得 TTY1 画面，但采集与 OCR 断言没有全部通过，保留相应日志。最终结果以下方记录为准，图片是浏览器页面实际截图，不是串口转绘。
- 本轮只覆盖 OVMF/UEFI 的图形 TTY；未测试 Legacy BIOS、KVM、真机或阶段 3 的窗口 UI。

## 最终结论：通过

1. 干净检出 `make all` 成功，使用本地 OVMF 从 ESP 启动。浏览器访问 `vnc.html`，到 websockify 的 WebSocket 返回 HTTP 101，RFB 连接成功。
2. COM1 报告 `GOP 1280x800 pitch=5120`；noVNC 画布同为 1280×800，顶部显示 `Meridian OS | TTY1`，可见 `TTY1 OS>`。见 [启动](01-tty1-boot.png)。
3. 从浏览器键入 `help`，按回车前已可见[输入回显](02-help-echo.png)；按 Enter 后看到[命令列表及新提示符](03-help-output.png)，COM1 一致。
4. 浏览器发 `Alt+F2`，看到独立的 [TTY2 提示符](04-tty2.png)，没有 TTY1 的 help 输出。再发 `Alt+F1`，返回 [TTY1](05-tty1-restored.png)，原命令历史仍在；切换前后 1280×800 的客体画布逐像素一致。COM1 同时记录 `[VT1]` → `[VT2]` → `[VT1]`。
5. 测试结束退出浏览器、websockify 和 QEMU。Browser 日志内 OCR 文本仅辅助定位，像素字体的误识别以浏览器原图和串口为准。

关键日志：[构建](build.log)、[QEMU 启动命令](qemu-command.log)、[QEMU 退出](qemu.log)、[websockify](websockify.log)、[浏览器](browser-test.log)、[COM1](com1-tty.log)、[COM2](com2-kernel.log)。失败尝试记录见 `attempt*`。
