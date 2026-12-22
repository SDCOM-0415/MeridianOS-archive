# TTY 滚屏修复：双固件回归

- 时间：2026-12-22 晚（UTC+08:00）。
- 主仓基线：`73235d2f4a09ceaabecadd687c2d16cf44eec4ad`（最新 main，已合并 GNU rm）。
- 修复源码：`11fa9eaa01a3a02b2cdda23a69d2ec4a7d335a40`（测试工作树与提交对象的树哈希相同）。
- 环境：自有 Debian 13 x86-64 容器，QEMU 10.0.13 q35 / TCG，256 MiB；无 KVM、无真机、无 Codespaces。Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、xorriso 1.5.6。默认模块配置。构建脚本与宿主测试保留原始锁定提交 `0d06084e6aa7020f2326897006c4d8359c4ba1a0`，未改工具标签、未触发常规 CI、未发版。
- 介质：双启动 ISO 通过光驱走 OVMF GOP（1280×800）和 SeaBIOS VBE（1024×768）。滚屏用例只用 Live RAMFS、不挂载硬盘；另行运行普通 smoke 的双链冷启动、重启、虚拟控制台、异常与暂存测试盘的 virtio 往返检查。

## 问题与证据

旧 `next_line()` 每次在底部滚一行都调用 `os_text_show()`，先涂掉整个 VRAM，再画字符环。旧版两条启动链都用不改变清屏及渲染逻辑的单次暂停探针，在第一次底部滚动的整屏擦除之后、重绘之前写入调试标记并停住。GOP 和 VBE 真实 QMP 截图均测得 **0 个前景像素**（[`pre-uefi/`](pre-uefi)、[`pre-bios/`](pre-bios)）。这是刻意暂停捕获的中间帧，不是对闪烁时长或刷新频率的测量；未修改的基线也另作稳定状态与输出比对。

新路径在旋转现有字符环之前比较新旧行，跳过未变字格，按终态颜色写入变更字形，只清空新的底行。没有显存读回、整屏缓冲分配或硬件垂直同步；初次显示、显式 `clear` 和 VT 切换仍使用完整显示路径。测试未发现终态残影或光标错位；不宣称所有硬件都没有撕裂。

| 验证 | 结果 |
| --- | --- |
| 干净构建 `make -j6 all iso` | 通过，ISO 两个 El Torito 条目有效。见 [构建日志](build/fix-build.log) 与 [产物 SHA-256](build/image-sha256.txt)。 |
| QEMU 双链滚动、逐字换行、长输出、`clear`、虚拟终端切换 | 通过。每条链执行 8 次 `help`，写入并用 `cat` 回读 15 条编号长行（含自动折行），检查串口无漏行；通过串口热键及 PS/2 Alt+F1 往返，逐像素比较 TTY1/TTY2 恢复及再次清屏；未植入暂停的旧版与修复版最终滚屏图像逐像素相同。 |
| `make -j2 smoke` | UEFI 和 BIOS 均通过，见 [日志](build/fix-smoke.log)。 |
| TTY 宿主回归 | ASan/UBSan（不含 LSan）对比 63,658 个像素与内部状态检查点，覆盖两种缩放、字宽、光标、环回、软／硬换行及隐藏终端。重复行底部 LF 从 1,729,980→20,200（VBE）、2,268,940→25,240（GOP）写入像素；两条链都不再整屏清空。密排图案也验证了每个网格像素至多写一次且不写到边距。见 [前](host/before.log)／[后](host/after.log)／[密排](host/dense.log)。 |
| 完整 `make check` | **未全过。** `test-surface`、`test-boot-map`、`test-tty`、`test-console` 通过；锁定工具的旧 `test-shell` 在第 158 行仍期待旧版 `rm -f /NO*` 的通配符警告，未改基线也在同一行失败。显示修复不涉及这条用例，也不改工具 pin。余下 23 项 Python 单测另行运行、全部通过。见 [基线](baseline/make-check.log)／[修复](build/fix-check.log)／[Python](build/fix-python.log)。 |

截图：[前后对照](qemu-before-after.png)、[UEFI 滚动](fix-uefi/02-scrolled.png)、[Legacy 滚动](fix-bios/02-scrolled.png)。串口：[UEFI](fix-uefi/serial.log)、[Legacy](fix-bios/serial.log)。

## 复现命令

在对应的主仓检出目录中，使用 AGENTS.md 指定工具链，并按需显式设置匹配的 `OVMF_CODE` 和 `OVMF_VARS`：

```sh
make -j6 all iso
make -j4 check
make -j2 smoke
tools=$(make -s tools-dir)
PYTHONPATH="$tools" python3 -B -m unittest discover -s "$tools/tests" -p 'test_*.py'
# archive_dir 是此验收记录目录；Python 滚屏脚本需要 Pillow。
for fw in bios uefi; do
  python3 "$archive_dir/reproduce/tty-scroll-qemu.py" --firmware "$fw" \
    --iso build/MeridianOS-x86_64.iso --out "scroll-$fw" \
    --ovmf-code "$OVMF_CODE" --ovmf-vars "$OVMF_VARS"
done
sh "$archive_dir/host/scroll-host.sh"
sh "$archive_dir/host/scroll-dense.sh"
```

旧版暂停截图：单独检出基线，在**测试副本**应用 [暂停探针补丁](baseline/observe-between-clear-and-redraw.patch)，重新构建 ISO，对上述 QEMU 命令追加 `--probe`。基线宿主测试加 `--baseline`。无本地 Git 历史时须先取得基线提交供逐像素参考。首轮验证脚本遇到的 AF_UNIX 沙箱限制、旧测试命令误把 `echo` 当打印命令、提示符同步错误，均保留初始失败日志；最终使用本地 FIFO、`write`/ `cat` 和精确提示符同步重跑通过，不是对内核失败的豁免。
