# v0.1.6 安装 0% 停止：根因与覆盖安装回归

- 日期：2026-12-21（UTC+08:00）。主仓提交 `d79dfcaee5e550fe55a07b65b929e9e037972804`，本地测试树 `3512352510cc2c6c50327d7c8594131ed0cf52a0`。
- 环境：自有 Debian 13 x86-64 容器，QEMU q35/TCG、SeaBIOS 与 OVMF；只用临时文件虚拟盘，不接宿主块设备；ISO 只读。未再次实测 VMware。
- 原版基线：v0.1.6 指向 `c1774abcaa1194cc9b6b04ec4221b5a46758db89`。盘能进入候选名单说明探测时 LBA 0 和 LBA 34 为零。选择及清盘确认后，原版先显示 0%，再校验身份并扫描盘的每个扇区。非零内容、AHCI 读取/超时、设备复核失败均可停在 0%，没有进入原先的写盘阶段。截图不能确定 VMware 实际分支。
- 复现：只在 128 MiB SATA 文件镜像末扇区写入标记，其余扇区为空。旧版列为候选，实际拒绝，整盘 SHA-256 未变。现场 COM2 若有 `AHCI: port … offline`、`command timeout` 等可区分 I/O 报错；旧 `cannot verify empty install target` 单独出现不能证明 VMware 上有旧数据。
- 新版：两次明确确认且每屏默认返回；复核设备身份和必要盘面元数据后，重建必要引导区、主/备分区结构、双 FAT、目录及配置，不扫描全盘；不是安全擦除。检测到受保护的 Live／系统／挂载／管理盘、设备或关键元数据变化、实际读写失败时停止。旧自动化及 `disk` 初次建表仍走空白保护。
- 矩阵：BIOS/PS2 的 10 GiB SATA 带有效旧 GPT（简体中文），BIOS/COM1 的 128 MiB 空 SATA，UEFI/COM1 的 128 MiB 末扇区非零 SATA，UEFI/PS2 的 128 MiB 空 SATA。逐组验证两个默认返回不写盘、明确确认后安装、源 ISO 和未选盘校验不变、拔光驱独立冷启动并看到 FAT32。GPT→Legacy 路径核对旧主/备 GPT 签名不残留，UEFI 路径核对新主/备 GPT CRC。另验证作为 SATA 硬盘呈现的可识别 Live 镜像不会被选中。
- 在验证树运行 `make -j4 all check iso live-usb`、`make smoke`。截图来自实际 QEMU 显存，串口、启动命令和可重跑试验在同目录的文件与压缩包中。

复跑示例（需要 QEMU、OVMF、Pillow 与项目标准构建工具，目标为隔离虚拟镜像）：

```sh
make -j4 all check iso live-usb && make smoke
TOOLS="$(make -s tools-dir)"
T=/path/to/archive/test_overwrite.py
python3 "$T" --build build --tools "$TOOLS" --out /tmp/overwrite-gpt --firmware bios --input ps2 --size 10240 --language zh-CN --case gpt
python3 "$T" --build build --tools "$TOOLS" --out /tmp/overwrite-tail --firmware uefi --input serial --size 128 --language en --case tail
python3 "$T" --build build --tools "$TOOLS" --out /tmp/overwrite-empty --firmware uefi --input ps2 --size 128 --language en --case blank
python3 "$T" --build build --tools "$TOOLS" --out /tmp/overwrite-protected --firmware bios --input serial --size 128 --language en --case protected
```

基线复现需用 v0.1.6 的产物并使用 `--firmware bios --input serial --size 128 --language en --case baseline-tail`。所有验证记录以普通 Git 对象保存，不包含虚拟磁盘本体或构建缓存。

关闭泄漏检测后，ASan/UBSan 的 9 组宿主测试通过，覆盖身份/布局变化、受保护盘、读取失败零写入、写入或刷盘失败不提交启动记录及两种引导布局的元数据清理；首次 LeakSanitizer 受容器 ptrace 限制的日志保留。三语向导的 30 组宿主菜单测试也通过。同次 Live 启动内固定首次允许的元数据快照；如果目标布局改变或盘故障隔离，应核对设备并重启 Live 重新探测。不支持热插拔，也不保证识别未经项目构建的自定义 Live 布局。
