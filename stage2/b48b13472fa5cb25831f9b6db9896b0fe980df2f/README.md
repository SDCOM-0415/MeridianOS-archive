# 安装向导按键菜单：受控验收

测试日期：2026-12-21（UTC+08:00）。主仓提交：`b48b13472fa5cb25831f9b6db9896b0fe980df2f`，验证树 `90cad5992587e2bca6575bda923a3488b80f9bf7`（本地提交 `a12da4b731d591e3ba264f45136bb8f3ad3b1733`）。Debian 13 自有容器，QEMU 10.0.13 q35，SeaBIOS / OVMF，实际检查 TCG （无 KVM）。均为隔离临时文件镜像，无宿主盘。未使用 Codespaces、未触发日常 CI、未推 tag 或发版。

## 结果

- 基线 `33f5703`：SeaBIOS 上旧向导要求输入盘编号，Down + Enter 无法选择显示的盘，未改写目标。见 `baseline`。
- 正式验证：BIOS + PS/2 SATA 128 MiB（简中进入、繁中安装），UEFI + COM1 SATA 10 GiB（繁中进入、英文安装），BIOS + COM1 Virtio 128 MiB（英→英），UEFI + PS/2 Virtio 128 MiB（英→简中）。
- 每组在两块空盘之间移动选中项，验证 Esc 逐级返回、顶层取消后 Shell 历史正常、当前语言预选、清盘默认返回、手打 yes 不确认、切换虚拟控制台后撤销已选的清盘确认并重绘。明确选择清盘才写入；移除 ISO 和未选盘后只保留安装盘，随后以同固件两次独立冷启动，确认语言、FAT32 DATA 和文件保留，未选盘与 ISO SHA-256 不变。OVMF 两次冷启动均从新的 VARS 文件开始。
- `make -j4 all check iso live-usb`、`make smoke` 双链、`make BUILD=<隔离目录> INSTALLER=0 all check`。宿主 ASan/UBSan 测试另覆盖分段 CSI/SS3、裸 Esc 超时、CRLF、Ctrl+C、VT 隔离、确认队列、非 Live 及过量磁盘、失效身份和仅标记盘测试路径。本环境不支持 LeakSanitizer；失败日志保留后，关闭 leak 检测重跑。
- 早期笔记：一次测试入口误用小写语言参数，一次用带参数的 `echo` 验证历史（该 Shell 仅支持 `echo on/off`），改为 `hostname` 后重跑通过；原日志仍保留。
- 未验证 VMware 上的新菜单或物理设备。这一批没有扩大磁盘或文件系统的支持范围。

## 复跑

从主仓验证树，安装 QEMU、SeaBIOS/OVMF、Pillow 及常规构建工具：

```sh
make -j4 all check iso live-usb && make smoke
TOOLS="$(make -s tools-dir)"
T=/path/to/this/archive/test_install_menu.py
python3 "$T" --check-vt --build build --tools "$TOOLS" --out /tmp/menu-bios-ps2 --firmware bios --input ps2 --size 128 --language zh-CN --installed-language zh-TW
python3 "$T" --check-vt --build build --tools "$TOOLS" --out /tmp/menu-uefi-serial --firmware uefi --input serial --size 10240 --language zh-TW --installed-language en
python3 "$T" --check-vt --build build --tools "$TOOLS" --out /tmp/menu-bios-serial --firmware bios --input serial --size 128 --language en --installed-language en --bus virtio
python3 "$T" --check-vt --build build --tools "$TOOLS" --out /tmp/menu-uefi-ps2 --firmware uefi --input ps2 --size 128 --language en --installed-language zh-CN --bus virtio
```

直接预览的 PNG 是 QEMU 的显存导出；归档包包含完整串口、启动命令和更多截图。日志、图片和复现脚本均以普通 Git 文件存储。
