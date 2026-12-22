# Meridian OS 全屏刷新回归

- 测试日期：2026-12-23（UTC+08:00）；容器时间 2026-12-22 UTC。
- 基线：`95f3ddd6f4783d7ba0dcd36625cbb40a4c53595e`；修复：`b8ec157c8125a2c890f0df800b5623f6f06449a4`。本地候选树与发布 Git 对象树均为 `86e186ae3b3c71a570350a82d487b7d3fc156225`。
- 工具锁定：`tools-20261222-gnu-rm`，`f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，未变更。
- 环境：自己的 Debian 13 x86-64 容器，QEMU 10.0.13、q35、TCG（未用 KVM/真机）、SeaBIOS VBE 1024×768 与 OVMF GOP 1280×800。同一套源码构建 Live ISO/EFI/BIOS 磁盘镜像；额外 SATA 数据盘均为私有 QEMU 临时文件，不接触宿主真实磁盘。Rust 1.85.1、Clang/LLD 19.1.7、NASM 2.16.03，宿主 GCC 14.2.0。v0.1.11/v0.1.12 是本地构建参数，用于模拟旧盘与新版介质；没有推 tag、发布或触发常规 CI。

## 修复与证据

基线安装菜单下移时，`os_tty_clear` 先调用 `os_text_show`，后者把帧缓冲全部涂成背景再重画。用只在这一调用边界暂停的[探针](baseline-menu-pause.patch)分别在真实 QEMU 扫描输出截到 [GOP 空白中间帧](uefi-before.png)和 [VBE 空白中间帧](bios-before.png)。这是人为暂停以观察本来很短的中间状态，不测真实闪烁时长。

新实现用约 20 KiB 字格快照，复用字符环差分而不配置第二个像素帧缓冲或读回显存。一次安装/升级/磁盘事件先组成最终字格图，再提交变化字格及光标；确认后，先提交开始画面、再进入同步 I/O，后续进度仍可显示。切换 VT 时不先展示未解除的确认；COM1 输出协议不改。启动日志交接等待首提示符；panic 先输出诊断串口，再以分区的最终颜色绘制，不依赖快照、堆分配或待完成的正常终端事务。显式 `clear` 的终态仍是清空；这里消除的是不必要的空白**中间**帧，不承诺硬件垂直同步或真实显示器零撕裂。

## 结果

- 构建和 `make check` 通过（宿主程序、23 个 Python 测试）；`make smoke` 双链通过，含冷启动/复位、PS/2、串口、TTY、virtio、异常日志。
- 宿主实际 Shell/磁盘菜单/TTY/日志代码（磁盘服务用隔离桩），3 种尺寸各 53 个检查点，共 159 帧。旧版和修复版最终像素、COM1/COM2 摘要完全一致；1280×800 安装选盘下移从 1,384,820 次像素写减到 **432**，标题区域从 33,200 次写降到 **0**，整帧不再中途全空。日志、panic 与普通菜单也不产生整屏预擦。
- 独立文本层 ASan/UBSan（无 LSan）逐字节对照 54,496 个检查点；32,690 次合帧及 5,504 次直接清屏未发现单次操作内同一像素被二次写入。覆盖 CJK 宽字、光标、UTF-8、滚屏、隐藏/切换终端与小大屏。
- 两条 QEMU 链均操作安装/升级/磁盘向导（含默认“返回”、Esc、Ctrl+C、切走后确认去武装、键盘/串口对照）、长输出滚屏、清屏、VT 互返及故障画面。开关菜单的串口记录不重刷；取消操作前后的测试盘 SHA-256 相同。首次 UEFI 用例向串口分开写入 ESC 序列，在繁忙主机上前导 ESC 被当成单键；保留失败记录，按完整序列一次写入后复跑。
- 另用同一修复镜像在 SeaBIOS 的隔离盘上确认执行升级，验证出现进度并成功完成；只验证此路径的显示与流程，没有额外做升级后真机/硬盘冷启动验收。
- 固定终态示例：[UEFI 安装向导](uefi-after.png) · [Legacy 磁盘菜单](bios-after.png)。[完整压缩包](full-refresh-evidence.tar.gz)含原图、COM1/COM2、命令日志、宿主和 QEMU 复现脚本、失败与重跑记录；真机与垂直同步未验证。

## 复现

```sh
# 主仓候选，另检出基线用 VERSION=v0.1.11 构建旧 ISO。
make -j6 VERSION=v0.1.12 all iso check
make -j2 VERSION=v0.1.12 smoke
# out_dir 是完整压缩包解压目录，OVMF_CODE 和 OVMF_VARS 指向匹配的固件文件。
for fw in bios uefi; do
  python3 "$out_dir/reproduce/full-refresh-qemu.py" --firmware "$fw" \
    --iso build/MeridianOS-x86_64.iso --older-iso "$older_iso" --out "tty-$fw"
done
# 在主仓基线测试副本应用探针，重新打 ISO，运行同一个脚本并加 --probe。
# 宿主测试详细用法见压缩包 host/README.md。
bash "$out_dir/planes/run-planes.sh" "$main_checkout"
```
