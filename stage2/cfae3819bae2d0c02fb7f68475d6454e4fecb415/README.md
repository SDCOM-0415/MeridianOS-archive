# Shell 工作目录提示符验收

- 日期：2026-12-22（UTC+08:00）
- 主仓：`cfae3819bae2d0c02fb7f68475d6454e4fecb415`
- 工具快照：`8ce2a2f8082c3ed1ae9c066887f6ebe15a47f862`（由 Makefile 按 SHA-256 校验）
- 环境：独立 Linux x86-64 容器；QEMU 10.0.13 / TCG，SeaBIOS + OVMF；Clang/LLD 19、Rust 1.85.1。不使用 Codespaces、宿主盘或 VMware。

## 命令和结果

```sh
make -j4 all check iso
make -j2 smoke
TOOLS=build/meridian-tools/8ce2a2f8082c3ed1ae9c066887f6ebe15a47f862
for fw in bios uefi; do
  python -B test_fat32_prompt.py --build build --tools "$TOOLS" --out "/tmp/prompt-$fw" \
    --firmware "$fw" --input serial --language en --case blank --size 128
done
```

- 构建、宿主检查和 23 项 Python 测试通过。两条启动链均通过冷启动、复位、串口与 PS/2 双输入、两 VT 画面恢复，及原有磁盘/线程/中断检查；故意触发的 #UD 属于原有回归测试。
- RAMFS：TTY1 进入 `/WIN`，TTY2 保持根目录随后进入 `/TMP`；切换后各自恢复，`cd ..` 回根，错误路径不改变目录。
- FAT32 DATA：隔离 128 MiB SATA 盘双固件安装、移除光盘和再次冷启动。TTY1 显示 `/WIN/WORK`，TTY2 显示 `/WIN`；大小写规范化与 `pwd` 一致。日志同时确认安装前后启动介质与分区。
- 额外宿主测试使用真实 RAMFS/FAT32 提供者与内存盘，覆盖无额外磁盘 I/O 的提示符读取、目录重命名、最大深度、I/O 失败降级、重挂载；见 `cwd-check.c` 和 `provider-host.log`。
- 截图由 QEMU 显存抓取；不代表额外 VMware 或真机覆盖。

可直接查看四张 FAT32 提示符截图；其余文件和复现脚本位于 `evidence.tar.gz`。归档内容：`*-tty*.png`、`smoke.log`、`build.log.gz`、`serial-and-qmp.tar.gz`。
