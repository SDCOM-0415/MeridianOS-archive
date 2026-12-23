# 3A-3 受限 ext4 单文件只读验收

- 时间：2026-12-23 UTC。原始底座 `bfddd361e12a19f4185cff5a7d9ee5631403ee93`（Ring 3）；被测源码 `2ba37bd57b10c763e8ebf154d27d8a6cf1e36ff4`，树 `55b7bbbc662e8f624adcbe5e1a69199cb55f06a5`。
- 环境：Linux x86-64 隔离工作树，QEMU Q35 TCG 单核 256 MiB，SeaBIOS VBE 1024×768、OVMF GOP 1280×800；未用 KVM。使用经校验的项目工具缓存，mke2fs/e2fsck/debugfs 1.47.2；见 `environment.log`。未挂载、读写真实磁盘；所有 ext4 卷均为离线生成的文件盘。
- 变更：`EXT4_PROBE` v1 可选表尾读取同一只读 profile 的单层绝对路径文件。只接收公开根与公开常规文件、直接初始化单 extent、单链接、1–1024 字节，不扩大功能位白名单。路径或最终快照失败不会发布报告。保留旧诊断 ABI 和 Shell；测试镜像中的 `xf` 由外置临时测试补丁引入，不是产品命令。
- 限制：不是 ext4 通用驱动、挂载、VFS 权限执行、用户态调用、写入、日志恢复、系统卷识别或根卷切换；不验证用户数据内容或整个卷的分配关系。未做实机、VMware 与并发介质变更验证。

## 结果与定位
最终源码两轮各通过 48 次实际 Live 启动（每种固件 24 次）。保存原始块统计的第二轮共有 52 块临时 HDD、52 张实际控制台截图。两轮临时盘均零写入、零写字节、零 flush，前后整盘 SHA-256 一致；生产版另有两条 stock smoke 和 14 张截图。

| 内容 | 核对材料 |
| --- | --- |
| 最终宿主生产解析器 49 项、额外 5 项指针/长度守卫 | `file_host-final.log` |
| 表尾 ABI 能力探测、引用租约与停止重启、后置 GPT 失败清零、缺回调/读失败清零 | `file_service-final.log` |
| 根目录既有诊断 394 项回归及存储服务生命周期回归 | `host-final.log`、`service-final.log` |
| 双固件实际运行及无写入审计 | `guest-blockstats.log`、`audit-final.log`、`guest-blockstats/`（串口 COM1、内核 COM2、QMP、块记录、前后 SHA-256、PNG） |
| 干净生产配置构建及启动回归 | `control-*.log`、`build-*.log`、构建摘要、`stock-smoke/` |
| 独立测试钩子与镜像来源 | `final-test-only.patch`、`final-probe-build.log`、`final-probe-image.sha256` |

矩阵含 Virtio/AHCI、跨 inode 表块、带 NUL 的 7 字节样本、恰好 1024 字节、超过上限、16/17 分区边界、缺项、无效路径无块 I/O、私有目录/文件、特殊权限位、符号链接、目录、带扩展属性、脏卷、子 inode CRC、分配位图、重名、重复 PARTUUID、重复 FS UUID、文件数据块 EIO。正常样本用 `e2fsck -fn`、`debugfs stat/dump` 核实 UID 70234、GID 80000、0644 和预置数据。所有拒绝由测试钩子断言报告清零；镜像只读路径的每次运行均断言临时 HDD 写入次数、字节数及 flush 次数为零，并核对整盘前后摘要。独立 stock smoke 会测试其原有写后恢复流程，不计入只读矩阵。

## 复现

在精确源码检出中，并配置项目所需 Rust、C/汇编工具、QEMU/OVMF、Python Pillow、e2fsprogs 后：

```sh
# E 为解包的 records 目录。K 为已经按 Makefile 固定 SHA 校验的工具缓存。
bash "$E/file_host.sh"
bash "$E/file_service.sh"
bash "$E/host.sh"
bash "$E/service.sh"
for variant in default without-probe without-tools; do
  bash "$E/build.sh" "$NEW_OUTPUT" "$variant" "$K"
done
bash "$E/smoke.sh" "$NEW_OUTPUT/stock-smoke" build/default
# 接下来只在单独检出的测试树中修改 Shell，不提交/发布。
python3 -B "$E/prepare-probe.py" "$TEST_WORKTREE"
# 在测试树 Makefile 固定缓存就绪后：
make --jobserver-style=pipe -j4 all iso
python3 -B "$E/guest.py" build "$NEW_OUTPUT/matrix"
python3 -B "$E/audit.py" "$NEW_OUTPUT/matrix"
```

已保留开发期失败：最初 Python 守卫写成 C 的 `sizeof` 语法；初版 xattr 夹具未启用 `ext_attr`，debugfs 未真正写入属性，修后显式 `ea_list` 校验；首次误将快速链接的内联字节当块号，已修正；测试镜像仅构建 ISO 导致 QEMU 通用启动工具缺少 Virtio fixture，补 `make all`；初版拒绝 `/..` 前进行了三次 GPT 扫描，文件系统未读取但提前拒绝断言失败，最终源码改为传输层调用前拒绝。原始开发日志与失败截图仍在包内。
