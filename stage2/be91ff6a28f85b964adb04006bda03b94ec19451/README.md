# 2026-12-22：`runaway` 彩蛋验收

- 主仓提交：`be91ff6a28f85b964adb04006bda03b94ec19451`（本地构建树 `43c50234bcdf366edfb649d2547821618b358d50`）。
- 自有容器，x86-64 QEMU 10.0.13、q35、TCG（无 /dev/kvm）；SeaBIOS/VBE 1024×768 走 COM1，OVMF/GOP 1280×800 走 PS/2。Clang 19.1.7、Rust 1.85.1（随 Rust 分发的 LLD 19.1.7）、NASM 2.16.03。测试均为临时虚拟 SATA 盘，不挂宿主硬盘。
- `make BUILD=/tmp/eggb all iso`、`make BUILD=/tmp/eggb check`、`make BUILD=/tmp/eggb smoke` 通过；固定工具提交 `0d06084e6aa7020f2326897006c4d8359c4ba1a0`。5 个宿主程序、23 个 Python 用例和双启动链回归通过。首次搭建工具链时发现解包竞争及缺少 Clang 标准头文件，失败记录保留，修正环境后重跑成功，未修改项目工具链配置。
- 两条链均从 Live ISO 启动：创建临时目录树，每轮分别取消，尝试切换 VT 后继续（已取消）；完整确认后只清 RAMFS，安装盘和未选盘整盘 SHA-256 相等。
- 两条链从测试 SATA 安装盘独立冷启动：第三轮直接回车取消，关机后全盘一致；重跑三次 `y` + Enter，DATA 的子目录和文件删除，写新文件后拔介质再次冷启动读回。DATA 之前/之后的全部扇区（含启动、语言、分区信息）及未选盘都与原字节一致。
- 宿主用例另覆盖打开编辑器/另一 TTY 不在根目录时拒绝、只显示帮助、无法用 `-f` 跳过、队列预输清空、串口 CRLF 合并、原 `rm /` 保护不退化。TTY 不区分物理键盘与模拟输入；验证不把已排队的多个确认跨轮复用。未对真机/VMware 或物理断电做测试；删除不保证安全擦除，I/O 失败时可能部分完成。
- 三次确认和冷启动画面取自 QMP screendump。完整串口、QMP、构建日志和其余截图在 `runaway-evidence.tar.gz`；外置回归脚本仅存本档案，不进入主仓或工具固定清单。

## 重跑

在源码根目录执行 `make BUILD=/tmp/eggb all iso check smoke`。如需指定固件路径，按主仓手册设置 `OVMF_CODE` 和 `OVMF_VARS`。
```sh
tools=/tmp/eggb/meridian-tools/0d06084e6aa7020f2326897006c4d8359c4ba1a0
for case in 'bios serial' 'uefi ps2'; do
  set -- $case
  python3 /path/to/test_runaway.py --build /tmp/eggb --tools "$tools" --out "/tmp/runaway-$1" --firmware "$1" --input "$2"
done
cc -std=c17 -DOS_SHELL_HOST_TEST -Iinclude -I/tmp/eggb/generated -I"$tools/tests" -Wall -Wextra -Werror \
  /path/to/test_runaway_host.c src/kernel/{shell.c,shell_tools.c,shell_files.c,shell_glob.c,shell_file_commands.c,tty.c,locale.c} \
  src/arch/x86_64/platform.c /tmp/eggb/host/{tty_input.o,ramfs.o} -o /tmp/eggb/test-runaway
/tmp/eggb/test-runaway
```
