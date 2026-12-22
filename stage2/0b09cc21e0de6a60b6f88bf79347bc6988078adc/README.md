# 阶段 2：光盘升级与 Live 磁盘写入边界

- 日期：2026-12-22（UTC+08）；主仓受验提交：`0b09cc21e0de6a60b6f88bf79347bc6988078adc`（代码树与本地 `c33c290` 完全一致），上游基线 `b829692ce42b83bacdf684b25946f9880ab581ef`。固定的构建/测试工具：`0d06084e6aa7020f2326897006c4d8359c4ba1a0`。
- 环境：自有 Debian 13 Linux 容器，QEMU 10.0.13 q35，TCG（无 /dev/kvm），SeaBIOS 和 OVMF。用临时普通文件磁盘与只读 ISO，不使用宿主块设备。正式 v0.1.8 的 ISO 来自 GitHub Release，核对了发布的 SHA256SUMS；新版用本地 `VERSION=v0.1.9` 测试构建，未发布也未创建标签。
- 新版构建：`make -j4 VERSION=v0.1.9 BUILD=/tmp/upgrade-final-build all check iso live-usb`；宿主 C/Rust 测试和 23 个 Python 单测均通过。Clang/Lld 19.1.7、Rust 1.85.1、NASM 2.16.03、xorriso 1.5.6。启动回归：`make -j1 VERSION=v0.1.9 BUILD=/tmp/upgrade-final-build smoke`；OVMF 1280×800 GOP、SeaBIOS 1024×768 VBE，两条链的冷启动、重启、PS/2、串口、TTY、PIT/调度及 virtio 读写还原均通过。
- 截图为 QMP screendump 捕获的实际运行画面；关键日志可单独阅读，完整串口、测试命令、截屏与早期失败日志在 `test-logs-and-additional-screenshots.tar.gz`。不归档虚拟机磁盘、工具链缓存或真实数据。

## 光盘升级

从 v0.1.8 ISO 分别以原固件安装到 256 MiB SATA 文件磁盘。拔光盘建立旧版本基线：硬盘启动、/WIN/STATE.TXT 有内容、语言简体中文已持久。插入测试新版 ISO 发起 `upgrade`：

- 看见两个版本和两次默认返回的确认。取消后整盘 SHA256 不变。
- 在备用 PE 写入以及最终切换点注入 I/O 故障；停机后拔光盘，旧系统仍能冷启动、读取原文件和语言。对最终切换使用 `blkdebug` 的 `iotype=write`（SeaBIOS LBA 0、OVMF LBA 4130）。早期未限定 I/O 类型的注入还可能触发提交前的读校验，不能当成纯切换写失败的证据，原始日志及脚本一并保留。
- 正常升级后拔光盘，`version` 显示测试版 v0.1.9，原文件可读取、默认语言仍为简体。镜像升级前后 DATA 全分区 SHA256 相同，LBA 35 语言扇区逐字节相同。同版拒绝且散列不变。
- 宿主模拟：`python3 test_upgrade_slots.py <源码目录>`；672 个 BIOS/UEFI 中断点覆盖三轮槽轮换与重试，属于模拟，不替代 QEMU。另在源码根目录执行归档中 host-ui.sh 覆盖真实 Shell/TTY 与模拟安装器的键盘/串口、确认、取消、旧 ABI 和中英文提示。

复现升级（两个固件分别运行，`--old-build` 目录将已校验的旧 ISO 放为 MeridianOS-x86_64.iso）：

```sh
python3 test_cd_upgrade.py --old-build "$OLD" --build "$NEW" --tools "$TOOLS" \
  --out results-bios --firmware bios --language en --input serial --fault 8222 --fault 0
python3 test_cd_upgrade.py --old-build "$OLD" --build "$NEW" --tools "$TOOLS" \
  --out results-uefi --firmware uefi --language en --input serial --fault 8222 --fault 4130
```

范围：标准 Meridian OS 安装布局，设备正确执行刷新及原子 512 字节写入。VMware、实机、KVM、撕裂扇区及自定义引导程序未验证，不据此承诺安全恢复。

## Live

- SeaBIOS + SATA、OVMF + Virtio 均用集成版 Live ISO 测试：空闲后切换三语、创建和读取内存文件、检查磁盘并取消安装，随后正常关机。各有一块已安装盘和一块空盘，均以可写方式连接。
- 两种固件又分别用 `INSTALLER=0` 的构建验证同一规则，共比较八对完整 128 MiB 镜像，`cmp` 与 SHA-256 都一致；QMP 写入、失败写入和 discard/unmap 均为 0。禁用安装器的 ISO 来自仅含 Live 策略变更的独立构建，用于验证策略不依赖安装模块。
- 正向对照：显式挂载可写卷允许写入，卸载返回 RAMFS；之后从原磁盘冷启动，原文件、主动保存的文件和安装语言仍在。未以光盘结果代替实机原生 USB 验证。

复现命令：用 `python3 test_live_ro.py --help` 查看当前存档脚本参数；完整运行命令、QEMU 计数和两次磁盘摘要见日志压缩包。两个固件的整盘比对都使用可写镜像，并同时读取 QMP 写入/丢弃统计，不依赖把镜像设为只读。
