# 双终端目录改名后切回单行提示符

- 主仓：`KSL-SERVER/MeridianOS 61e62e1e71dfdebbaf285ef56bc8e55ed96a8deb`；测试树 `37f1ce5e025762b84ffd148f22d49f01d425988e`。对照 `c1ed186f00227a18b17dc582d855ada22c84a91c`，树 `855b48ce76750568840fbb285208bcb40198e419`。按树核对，未把本地临时提交当作主仓提交。
- 2026-12-24 18:58–19:20 UTC，x86-64 Linux 容器。结论：旧版在两个后端都能复现，最终版通过两个后端的宿主对照、两种配置的全新构建与默认 Live ISO 的两次启动。**FAT32 只在宿主验证；紧布局余 0 B。** 原日志、构建产物、门控与本地 PNG 的摘要及结论见 [vt-prompt.tsv](vt-prompt.tsv)。

## 现象与边界

VT1 在 `/OLD`，VT2 执行 `mv /OLD /NEW`。切回 VT1，旧版仍显示 `TTY1 OS:/OLD> `，但路径提供者和随后提交的 `pwd` 已是 `/NEW`。改名的是上级时也会复现。原因是切换重用原屏幕和串口回放，**不是目录快照漏项**。

普通 Shell 只缓存自己实际输出的目录。切回时，在既有差分帧内比对隐藏终端的旧前缀、未提交行、光标和余下单元；完整匹配且当前路径确已变化才重画这一行，随后继续正常呈现和 COM1 回放。只处理开回显的规范模式、可打印 ASCII 单行、新旧路径各不超过 128 字节。软折行、替换后放不下、显示不一致、编辑器、菜单、关闭回显与原始模式不刷新。长路径保持原本流式输出，不把截断前缀当作完整目录。未改 cwd、路径解析、目录句柄、挂载、权限或写入路由。

## 宿主对照

仓外 `bash compile.sh`、`bash run.sh`、`bash paired.sh` 与 `bash syntax.sh`；对照相同输入的旧版和候选。GCC 14.2.0，C17 `-O2 -Wall -Wextra -Werror -fsanitize=address,undefined -fno-sanitize-recover=all`，禁用泄漏检查；Rust 1.85.1 `-C panic=abort -C opt-level=2` 与 C++ 像素编解码未插桩。正式 Shell、TTY、console、text、surface、文件模块、Rust 注册表、RAMFS/FAT32；键盘及串口用替身，640×360 RGBX，104 列，DATA 只在进程内。磁盘菜单只提供只读清单并取消，不走实际设备操作。内核 Shell 没有独立登录界面。

- 第一次编译仓外替身时，`os_pcie_capabilities_v1` 原型误用 `os_pci_caps_v1`，`conflicting types`，rc=1，未进入测试。改为 `os_pcie_caps_v1` 后基线复现；旧版的 expected-stale 表示确认了错误，并非功能达标。
- 最终配对：RAMFS 对照 / 新版分别 20,758 / 20,806 项检查，FAT32 21,134 / 21,181。包含逐字节断言，非独立用例数量。每一后端各 19 次扩展改名核对、26 次完整参考帧比对。输入首/中/尾、末列正好容纳、缩短后清旧尾、未提交连续改名 11 次、反向 VT2、连续切换 12 次、滚屏后的完整末行均符合预期；历史、其他行与本终端未提交字节不变。
- 无改名、无关改名、超宽一列、光标位于折行前后、超过 128 字节的真实路径、提示后混入普通输出、菜单、原始模式和关闭回显均保持原画面；关闭回显时不回放隐藏输入。编辑中 RAMFS 拒绝移动祖先，FAT32 在移动后保留编辑行；取消后提示正确。RAMFS 全程无设备回调；FAT32 两版各 400 读、78 写、65 flush，均仅内存替身，**每次 VT 切换本身三项增量均为 0**。
- Clang 19.1.7 `-fsyntax-only`：按 RAMFS/FAT32/tools/locale/installer 顺序检查 11111、10111、01111、00111、11000、10000、01000、00000，另查 `OS_SHELL_HOST_TEST` 分支。

## 构建与体积

每个配置各自干净检出 313 文件；固定归档工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的 11 文件和宿主 19 项工具逐项验 SHA-256。GNU Make 4.4.1、Clang/LLD 19.1.7、NASM 2.16.03、mtools 4.0.48、dosfstools 4.2、xorriso 1.5.6。每种配置先运行 `nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [选项] tools`，再以 `all check iso usb` 替换 `tools`。紧布局选项为 `RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1`。

首版树 `deb6ef48766ba9e7489d00510c6f5c8bd61e9b42` 默认通过，紧布局在 5 个 C 测试和 23 个 Python 测试通过后，Live 1,032,192 B，超 512 B；`bios_image.py: error: PE exceeds the BIOS payload limit (1031680 bytes)`，rc=2，未生成该配置的 ISO/USB。以原参数只编译两个对象量测，合并前缀核对和隐藏行重绘，切换入口标冷路径；未改构建上限或删功能。最终两套构建各自通过 5 个 C 测试及 23 个 Python 测试。

| 配置 | 对照 Live B | 最终安装 PE B | 最终 Live B | 余量 B |
|---|---:|---:|---:|---:|
| 默认 | 1,017,856 | 477,184 | 1,019,904 | 11,776 |
| 紧布局 | 1,029,120 | 483,328 | 1,031,680 | **0** |

`python3 -B static-check.py` 核对两组 PE/PDB GUID、调试信息、ISO 主路径、两种 El Torito 入口、USB 双入口共五处 Live 字节及双 FAT。各组 81 个 COFF 相对对照：31 个完全相同，40 个仅时间戳不同；另 5 个主要非调试节原始内容相同（不推断重定位或调试表一致）；其余 5 个是 console、shell、main、tty 及嵌入安装 PE 的 payload。x86-64 COFF 布局：私有 `os_tty` 736→744，`os_shell` 11,144→11,280；各末尾追加 8、136 B，两 VT 共增 288 B。原末字段偏移不变，`os_tty_line_v1` / `os_termios` / `os_chardev` 仍为 136 / 16 / 16 B。

## 默认 Live ISO，原样双固件

19:20:24–19:20:39 UTC，`bash approved-window.sh approved-bios-uefi-once`。门控初稿误将两固件的正常关机日志都当作 ACPI S5，静态复核时按 `src/boot/uefi.c` 及 `src/arch/x86_64/platform.c` 更正，初稿未启动客机。最终门控持独占锁，先 SeaBIOS 后 OVMF，各一次、首错停、无重试。无 KVM，未插桩；无硬盘、无网络。命令要点：

```text
qemu-system-x86_64 -machine q35,accel=tcg -smp 1 -m 256M -nodefaults -device VGA -boot strict=on -nic none -monitor none -parallel none -display none -no-reboot -S -qmp stdio
  -drive if=none,id=meridianboot,format=raw,readonly=on,file=MeridianOS-x86_64.iso
  -device ide-cd,bus=ide.0,drive=meridianboot,bootindex=1
```

SeaBIOS 用 `-bios bios-256k.bin`；OVMF 代码只读、独立变量副本用临时快照。COM1 接输入管道和串口记录，COM2 只记内核日志。两个客机均报告 `MODULE unavailable id=6 status=-7`（无 DATA，FAT32 不可用）与 `Files: RAMFS (lost on reboot).`。

1. VT1 串口 `mkdir OLD`、`cd OLD`；Alt+F2 到 VT2，`mv /OLD /NEW`；串口 Ctrl+] 再按 1 回 VT1，尚未按回车就显示 `TTY1 OS:/NEW> `，随后 `pwd` 回 `/NEW`。
2. VT1 `mkdir SUB`、`cd SUB`，输入 `pd` 按左箭头；串口切 VT2，`mv /NEW /RENAMED`，Alt+F1 回 VT1。原生 PNG 第 10 行 `TTY1 OS:/RENAMED/SUB> pd`，光标在列 23 的 d 下（行列均从 0 起）。再串口切 VT2，`pwd` 仍为 `/`；切回 VT1，键盘按 w、回车，第 11 行 `/RENAMED/SUB`，第 12 行正确提示，光标列 22。
3. 两台 COM1 各 18 段、每台共 389 字节，分别逐字匹配仓外宿主预演；COM2 在交互期间未变化。每台两张 QMP 原生 PNG，按字体和色值逐像素验证整行、空白尾部、下划线光标与提交后的路径，并目检四张原图。只列摘要。两次 `shutdown` 退出码 0，ISO 与变量副本摘要不变。

| 固件 | 画面 | 启动与结束时 CD 累计读 B | CD 写 B / 写次数 / flush | 关机 |
|---|---|---:|---:|---|
| SeaBIOS | 1024×768 | 1,046,528 → 1,046,528 | 0 / 0 / 0 | ACPI S5 |
| OVMF | 1280×800 | 1,181,696 → 1,181,696 | 0 / 0 / 0 | UEFI ResetSystem |

未在客机验证 FAT32、紧布局、USB、安装盘或真机；不替代完整 smoke、登录、持久化或阶段总验收。
