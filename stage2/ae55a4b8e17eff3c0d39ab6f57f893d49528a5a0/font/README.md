# TTY 固定网格字形对照

2026-12-21，Debian 13 x86-64 容器，Clang/LLD 19、Rust 1.85.1、QEMU TCG（无 /dev/kvm）、SeaBIOS 和 OVMF。此处为**单独控制字形变量**的对照实验，故两幅截图仍显示同一旧版文案，不代表本批最终版本输出。

- 修前：主仓 `7f314bf66cf3757e48d321fb20224559142c3dcf`。
- 修后：在同一提交只替换 `src/kernel/text.c` 为本批字形补丁（Git blob `e14a68b39b4bac025655be5e4886a9dbe4438803`）。完整合并版验证参见批次总记录。
- 原因：`g/p/q/y` 字身被挤进第 1–4 行，其他小写圆弧用第 2–6 行，尾笔没有独立下伸区。原 1× 下采样还会漏掉奇数行、列的细笔画。
- 修复：同一 6×10 逻辑网格，基线在第 6 行之后（行号从 0 起），保留两行下伸和独立光标行。CJK 按 14+2 像素的度量放置；1× 取每个 2×2 块的覆盖率。不改变行距、列数、串口协议或原始宽字字库。

## QEMU 画面来源与结论

| QEMU 固件 | 修前 | 修后 |
|---|---|---|
| SeaBIOS，VBE 1024×768 | [原图](before-bios-tty.png) | [原图](after-bios-tty.png) |
| OVMF，GOP 1280×800 | [原图](before-uefi-tty.png) | [原图](after-uefi-tty.png) |

图为 QMP `screendump` 原始帧无损转 PNG，没有裁剪或绘制。修前、修后均在双启动链切换简繁中文，输入 `help`、`version` 并在 RAMFS 文件中回读 `help version lang   p g y   gyp jq   open typing happy`，复核缩放比例、字符形态与 TTY1 → TTY2 → TTY1 画面逐像素一致。完整帧 SHA-256 见各 `*-scanout.log`，COM1、COM2 分别见 `*-serial.log`、`*-kernel.log`。没有真机或 KVM 结论。

## 复跑

在主仓根目录设置 `D` 为本目录绝对路径；使用主仓固定 SHA、SHA-256 验证的工具、默认模块及一次性测试盘。两份检出分别运行以下命令，`LABEL` 对应 before 或 after：

```sh
make -j3 all check
python3 -B "$D/tty_compare.py" "$LABEL" "$D"
# 修后另跑像素回归：
sh "$D/check_text.sh"
```

- 首次修前构建失败：本地提取的 Clang 包装器经动态加载器调用时找不到 -cc1；见 `toolchain-initial.log`。改用原生 exec 和独立动态库路径后，修前补建和修后全新构建均通过 5 个 C 主机程序和 16 项 Python 测试。构建日志中的 `kvm (test)` 是单元测试模拟，不是 QEMU 实际加速方式。
- `tty_compare.py` 需 Pillow，读取一次性引导介质和测试盘副本；四次运行通过。
- `check_text.sh` 使用 GCC 14 ASan/UBSan（未启用泄漏检查，仅探测 C 路径）。1×/2×、语言包开/关四种组合均通过；检查 94 个可见 ASCII 与启用时全部 276 个宽字的覆盖、末列光标、折行滚屏、重绘和禁用回退。见 `host-tests.log`。
