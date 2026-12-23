# Meridian OS · 受限 ext4 → 静态 ELF 只读验证

源码提交、树与本地等价底座见 `source.txt`。基线为主仓 D-026 `213969ffd06cf583028ee6499089827e4026726a`，本地等价树 `619e44817ced27439799dfbfade4e0ee070f81c9`。验证环境与工具见 `environment.log`。验收日期为 2026-12-23 UTC。QEMU Q35/256 MiB/单核 TCG，分别实际从 SeaBIOS 和 OVMF 启动。仅使用合成临时磁盘文件；不挂载或访问真盘。

受信内核调用方显式给出 PARTUUID、二进制 FS UUID 和规范文件路径。桥接器先借用 ext4 v1 完整只读入口的模块引用，等两层最终复核成功、模块引用释放后才校验精确文件长度。调用方独占的 8 KiB 工作区在每个正常返回路径清空；无原始字节、入口、地址或可用装载计划外泄。通过只返回长度、LOAD 段数和计划页数。结构通过不代表磁盘内容已认证或安全执行。未修改启动、根卷、Shell、系统调用或持久格式。正式版本中无自动调用；受控 QEMU 检测从独立检出临时加入可信调用方，补丁单独保存。

## 结果

- 两个正式工作树通过 `make all check iso`，固定并校验工具提交；`make check` 23 个既有测试全部通过。两个无插桩构建都执行 SeaBIOS/OVMF 原版 smoke。
- ASan/UBSan 宿主桥接测试：21 个全功能用例与三个独立裁剪配置各 5 个，另对每配置检查 NULL 工作区。真实 Rust 路径与 ELF 验证器配合受控 provider，确认在读取、复核或引用释放失败时完全不调用 ELF 验证。对填了首块后失败/不完整返回，检查整块清空；无 provider、不足的表长度、无表尾函数分别拒绝。LSan 因执行环境 ptrace 不支持，保留原失败并只关闭漏检重跑。
- 每固件 17 项正式诊断样本，覆盖 128、4096、4097、8192 字节，以及 4112 字节的原生内置样本盘上副本。AHCI 和 virtio-blk 分别验证；体现为统计结果，磁盘样本没有映射、执行。负例包括短 ELF 头、首段/二段缺字节、坏魔数、8193 字节、ext4 超级块校验损坏、错 PARTUUID、错 FS UUID、非规范路径，以及首、次数据块各自的 I/O 错误。每例以真实 framebuffer 截图、串口和块统计记录。
- 各固件额外各跑一次 EXT4_PROBE=0 和 EARLY_ELF=0，均返回不可用、无盘读取增量。仅对诊断隔离盘承诺零写：QMP 报告写/刷盘计数为零，前后 SHA-256 相等；原版 smoke 自身的独立 virtio 往返测试仍按原设计写入并恢复其临时盘。
- 所有实际诊断调用均检查工作区全零、守卫字节、CR3 不变。无真机、根卷切换、用户态执行、普通 ext4 挂载、内容来源认证或原子快照验证。阶段仍未标完成。

## 可复现命令

配置编译工具、e2fsprogs、QEMU/OVMF、Pillow 和 Makefile 钉住的存档脚本。下列 `E` 为本包解压后的 `records` 目录。给探针用**单独**的干净检出，请勿发布临时补丁或任何生成的磁盘文件。磁盘矩阵默认顺序执行，向 `guest.py` 附加用例名可缩小范围。

```sh
# 正式干净检出
make -j4 all check iso
ASAN_OPTIONS=detect_leaks=0 bash "$E/host.sh"
bash "$E/smoke.sh" /tmp/disk-elf-stock build
# 同一源码提交的另一个专用临时检出
python3 "$E/prepare-probe.py" .
make -j4 all iso
python3 -u -B "$E/guest.py" build /tmp/disk-elf-guest
make -j3 BUILD=without-ext4 EXT4_PROBE=0 all iso
python3 -u -B "$E/guest.py" without-ext4 /tmp/disk-elf-cut-ext4 no-provider
make -j3 BUILD=without-early EARLY_ELF=0 all iso
python3 -u -B "$E/guest.py" without-early /tmp/disk-elf-cut-early no-provider
# 归档中的实际结果检查
python3 "$E/audit.py" "$E"
(cd "$E" && sha256sum -c SHA256SUMS)
```

失败记录包括最初未加载 e2fsprogs 环境与合成文件尾部零值被离线工具当成稀疏区域，未启动访客，已更换非零填充使成功样本具备真实第二数据块。LSan 环境限制如上。测试中其他失败若出现也保留原始轨迹。
