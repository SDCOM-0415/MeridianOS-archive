# 阶段 2 关闭验收：静态模块与 Live USB

- 测试日期：2026-12-21（UTC+8）。主仓目标 [`ecf02a094a522d3ca4b1b1fff5e778e11c28a502`](https://github.com/SDCOM-0415/MeridianOS/commit/ecf02a094a522d3ca4b1b1fff5e778e11c28a502)；实际构建与测试的代码树 `b50f84edb1e65601fe1f73d6f2afc669e8cb45f4` 对应 [`616b7ba6789c98c7d8f45ecc95a05e3465b5edf8`](https://github.com/SDCOM-0415/MeridianOS/commit/616b7ba6789c98c7d8f45ecc95a05e3465b5edf8)。交付提交仅追加文档、AGENTS 与验收状态；测试环境的原始提交与树见 [source-commit.txt](source-commit.txt)。
- 环境：独立 Debian 13 x86-64 容器、QEMU 10.0.13 q35/TCG、SeaBIOS 1.16.3 与 OVMF 4M（非 Secure Boot）、Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03。容器没有 KVM，未用 Codespaces、真实磁盘或真机。
- **S2-MOD**：[7 组宿主用例](module-host.log)，覆盖按依赖拓扑启动、缺失/循环、版本与容量拒绝、重复和资源上限、持有或过期引用、部分成功后的逆序清理、独立可选模块启动/停止/再启动。C 测试控制端也经 ASan/UBSan 运行（无 LeakSanitizer，Rust 对象未插桩）。[双固件生命周期试验](lifecycle.log)在临时副本用真实 tools 模块验证持引用拒绝停止、释放后停止、重启后命令可用。[必需 TTY 失败](required-fault.log)注入部分初始化后失败，在 Shell 提示符前记录安全停机；[全部五个可选功能裁剪](min-usb.log)仍从 USB 进入可交互基础 TTY。注入只在试验副本，见 [module/](module)；未提交生产故障分支。
- **S2-INST-2 / S2-INST-3**：[完整 Live USB 报告](live-usb/README.md)。USB 实际作为唯一启动介质，xHCI + 只读 USB storage，不接 CD、无预装系统。验证 COM1 与 PS/2、两个 VT、拒绝未标记盘与取消不改盘。安装仅使用新建的标记 128 MiB virtio 文件镜像；SeaBIOS 选择 Legacy MBR，OVMF 选择 GPT/ESP；断电拔除 USB 后，仅从安装盘冷启动。外部 mtools 和偏移读取确认 USB 中两种引导引用的 Live PE 完全一致，`fsck.fat -n` 成功。空白 USB 附独立目标盘的反例，SeaBIOS 画面拒绝启动、OVMF 回退，两盘未改动；这个差异为固件行为。[干净重建 USB](clean-usb.log)再次验证 exact 产物的两条 USB-only 启动，完整安装矩阵使用同代码的另一构建（各自 SHA 在日志中）。
- **阶段回归**：干净 `make -j3 all check iso live-usb`，[5 个 C 宿主测试、16 个 Python 测试](clean-build-summary.log)通过；[两条磁盘启动 smoke](clean-smoke.log)均通过，包括时钟、内存、PCI、PS/2、串口、VT 状态恢复、调度/回收与 virtio 往返。实际画面与串口见 [smoke/](smoke)。ISO 独立光盘路径此前已验证，USB 打包不替换 El Torito 官方入口。
- **长时回归**：[SeaBIOS 180.83 秒](stress/stress-bios.log)、[OVMF 181.13 秒](stress/stress-uefi.log)均通过；分别 104 / 103 轮、416 / 412 次 VT 切换、208 / 206 个线程回收、6 次受控磁盘往返，各自物理页计数不漂移、镜像逐字节恢复。[日志和实际截图](stress)。
- 不发版、不触发日常 CI；未把静态模块停止/启动当作运行时二进制装卸，USB 仅为固件启动路径。真机 USB、Secure Boot、内核 USB 驱动、通用真实磁盘写入和阶段 3 不在范围。

## 复跑

从主仓根目录运行；`EVIDENCE` 指向本目录副本。需安装 QEMU、SeaBIOS、OVMF、Pillow、xorriso、dosfstools、mtools 和主仓构建工具。若固件不在默认目录，传入匹配的 `OVMF_CODE` 与 `OVMF_VARS`。

```sh
make -j4 all check iso live-usb
make smoke
TOOLS=$(make -s tools-dir)
PYTHONPATH="$PWD/$TOOLS" python3 -B "$EVIDENCE/live-usb/live_usb_qemu.py" --help
PYTHONPATH="$PWD/$TOOLS/scripts" python3 -B "$EVIDENCE/stress/tty_stress.py" \
  --build build --firmware bios --seconds 180
PYTHONPATH="$PWD/$TOOLS/scripts" python3 -B "$EVIDENCE/stress/tty_stress.py" \
  --build build --firmware uefi --seconds 180
rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort \
  -C opt-level=2 -C no-vectorize-loops -C no-vectorize-slp src/kernel/module.rs -o /tmp/meridian-module.o
cc -std=c17 -Wall -Wextra -Werror -Iinclude "$EVIDENCE/module/module.c" \
  /tmp/meridian-module.o -o /tmp/meridian-module-test
/tmp/meridian-module-test
make BUILD=build-min SHELL_TOOLS=0 SHELL_RAMFS=0 SHELL_FAT32=0 \
  SHELL_LOCALE=0 INSTALLER=0 all check iso live-usb
```

USB 场景完整命令见 [Live USB 报告](live-usb/README.md)。模块故障与生命周期场景使用独立源码副本各应用 [required-failure.patch](module/required-failure.patch) 或 [lifecycle.patch](module/lifecycle.patch)，分别用 `make run` / `make run-bios` 对照串口；临时测试副本不要提交。此前试验未通过的脚本断言、重复输出路径及固件拒绝画面保留在 [attempts/](attempts) 和 [live-usb/attempts/](live-usb/attempts)。
