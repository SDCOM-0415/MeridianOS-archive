# 3A-3：受限 ext4 嵌套路径只读验收

- 原始底座 `34a2cf2eda10f99dc2ae349b5a53b04c832f7bde`（树 `ea3d38a45dc7282f9a44068307f57b9ad7920f14`），由主代理确认与主仓已推送 `825e9c15b1e7573dd2b28671707a661fab8b1a6e` 同树。本地被测提交和树见 `source.txt`。
- 日期 2026-12-23 UTC，隔离 Linux x86-64；QEMU Q35 TCG，单核 256 MiB；SeaBIOS / OVMF 各自启动 Live ISO。工具和版本见 `environment.log`。仅采用离线新建的临时文件盘，没有挂载或写入真实设备。
- `read_public_path` 是 EXT4_PROBE v1 独立按表大小探测的新可选表尾，原诊断和单层读前缀、结果结构、状态编号均保留。总长最多 256 字节，路径 1–5 个非空 ASCII 分量；每层单个目录数据块、最多 64 条有效记录，检查自身和实际父 inode、各层已分配范围/位图、CRC、other+x 与祖先不复用。最后仍只返回 1–1024 字节、单链接、other+r 的普通文件；拒绝特殊权限位和额外属性。读取成功仍须最终分区复核成功。不是 VFS 权限检查，不跟随符号链接；无 Shell/POSIX 接口、挂载、安装器、根卷切换或日志恢复。本轮未增文件系统特性白名单，未声称通用 ext4。
- 仅独立 guest 试验镜像包含 `xt` 测试钩子（`test-only.patch`），检查固定合成样本的原始 7 字节（含 NUL 和非 ASCII 字节）、完整 UID/GID、权限字和零填充边界。不修改产品路由。生产 EFI 静态检查确认不含该钩子的输出标记。

## 验收材料
正式顺序矩阵通过 46/46：SeaBIOS 23、OVMF 23，共 46 块临时 HDD、50 张运行截图。从启动到测试命令结束及关机前的每次 QMP 采样都为零写、零写字节、零 flush；关机后逐盘 SHA-256 相同。无改动候选与基线顺序 OVMF 对照的 stock/Live 四次均通过；正常产品双固件冷启动及 reset 的 stock smoke 通过，另有 14 张截图。

| 记录 | 材料 |
| --- | --- |
| 生产构建、产物摘要与裁剪 | `initial-build.log`、`production.sha256`、`production-static.log`、`cut-control.log` |
| 生产默认双启动 smoke（原 smoke 会写后恢复其独立测试盘，不计入零写入矩阵） | `stock-smoke-sequential/`、`stock-smoke-sequential.log`；并行首次 `stock-smoke/` 保留 |
| 宿主新路径 78 响应、4 个指针/长度守卫，含最长路径 26 个读位置按顺序分别注入 EIO（含读到文件之后最终 superblock） | `tree-host-verified.log`，保留初次 76 项通过日志 |
| v1 旧前缀、新表尾引用和迟到 GPT 失败，无半截报告 | `tree-service.log` |
| 原根检查 394 项、原文件读取 49+5、各自旧服务生命周期回归 | `base-*.log` |
| 双固件实际 QEMU 画面、串口、原始 blockstats 与前后镜像 SHA-256 | `guest-official/`、`guest-official.log`、`audit-final.log` |
| 同固件顺序对照，原始超时也留档 | `uefi-comparison/`、`uefi-comparison.log`、首次 `guest-final/` |
| 试验镜像外置夹具及可复现构建变更 | `tree_fixtures.py`、`probe.h`、`prepare-probe.py`、`test-only.patch`、`probe-build.log`、`probe-image.sha256` |

正向 `/etc/meridian/motd`（Virtio/AHCI）、恰好五分量、恰好 64 条目录；拒绝非法分量、超层、旧方法收到嵌套路径（无块 I/O）、路径缺失、父目录任一层缺 other+x、符号链接、65 条目录、损坏 CRC/位图、校验完好但父 inode 错配、当前 inode 错配、块复用、根/每个中间目录/叶数据的读失败。正例用独立 `e2fsck -fn` 与 `debugfs stat/dump` 核验。研发期 `make -q all` 对 phony 目标返回 1 的错误选项保持记录；正常独立编译运行通过。首次并行 OVMF stock smoke 在 OS 横幅前超时；功能矩阵也有在 ExitBootServices 之前超时的例子（保留黑屏实图、COM1/COM2、QMP 和明确的超时点），同一轮另有 OVMF/AHCI 通过。停止该轮，以同一 OVMF 二进制、同一测试轮逐项复跑，不更改产品、保护或超时阈值。为协调另一条测试线，中途主动停止的对照另记，不能计为失败或通过。没有将并行首轮异常笼统归因于代码或固件，也未忽略任何结果。

## 复现

准备项目既有工具链、QEMU/OVMF、Python Pillow、e2fsprogs 1.47.2 以及 Makefile 校验通过的固定工具缓存。E 指解包记录目录；在精确生产源码根：

```sh
make --jobserver-style=pipe -j4 all check iso live-usb
bash "$E/tree_host.sh"
bash "$E/tree_service.sh"
for test in host service file_host file_service; do bash "$E/$test.sh"; done
bash "$E/smoke.sh" "$OUTPUT/stock-smoke" build
make --jobserver-style=pipe -j2 BUILD=build/no-ext4 EXT4_PROBE=0 all check
```

然后只在分开的测试检出中运行：
```sh
python3 -B "$E/prepare-probe.py" "$TEST_WORKTREE"
cd "$TEST_WORKTREE"  # 相同源码，固定工具缓存就绪；临时插入的测试钩子不发布。
make --jobserver-style=pipe -j4 all iso
python3 -B "$E/guest-serial.py" build "$OUTPUT/guests"
python3 -B "$E/audit.py" "$OUTPUT/guests"
```

无实机、KVM、VMware、并发介质变更、通用权限、全卷所有 inode 或文件内容真实性验证。
