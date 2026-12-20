# Codespace noVNC 图形化测试（2026-12-20 23:23 CST）

- 环境：GitHub Codespace psychic-giggle-qrww9xwqqqv2wvx，root，最新 main 构建（CLANG=clang-18 LLD_LINK=lld-link-18）
- 方式：QEMU q35/512M/OVMF pflash/fat:rw:build/esp，-vnc :0；websockify --web=/usr/share/novnc 6080 localhost:5900；6080 端口转发公开，vnc.html 连接成功
- 画面：GOP framebuffer 1280x800 pitch=5120，深蓝黑背景白/青等宽文字；顶部 Meridian OS | TTY1，Switch: Alt+F1..F4 / Ctrl+Tab，提示符 TTY1 OS>
- 输入：noVNC 键盘输入 help 逐字回显，回车输出命令列表（help/version/echo/clear/meminfo/uptime/pci/ls/cat/write/mkdir/rm/edit/run/net/shutdown）并回到新提示符
- 串口：PS/2 keyboard ready、PCI scan、AHCI、net init、VFS ready
- 收尾：QEMU/websockify 已清理，Codespace 已停机未删除；截图仅浏览器观察，未保存文件
