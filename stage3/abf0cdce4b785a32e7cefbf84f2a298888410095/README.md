# Meridian OS 3A-3：受限 ext4 普通资料的两段只读访问

底座 `9d89649531265ff23a8193b026c20caf5e54dbfd`（树 `249c886be05268a235da2c0aa3fd24f95d100317`）。最终本地提交与树见 `source.txt`。2026-12-23 UTC；隔离 Linux x86-64，QEMU Q35 TCG 单 CPU，SeaBIOS 与 OVMF，原生 Virtio/AHCI。使用 Makefile 固定并校验的缓存及恢复工具链，e2fsprogs 从 Debian 签名索引下载的包仅私有解包。未接触、挂载或写入真实磁盘。

## 能力边界

- 新增可选内核 v1 尾 `read_public_extent_data`，显式 PARTUUID + 预期 FS UUID 和原公开路径/权限校验，完整读取 **1–8192 字节**普通资料；只允许 inode 内深度 0 的一个或两个已初始化区段。两段只覆盖逻辑块 0 与 1，各自长度 1；物理可不相邻且逆序，但不得重叠、越界、未分配或撞到祖先目录块。核验全部数据块后才读第一块，每块按逻辑顺序拼接，末尾卷/分区复核通过才可用；失败清空有效输出缓冲和元数据。
- 单组、无日志白名单不变；不支持树间接节点、稀疏、未初始化区段、符号链接、磁盘写入等。调用方必须拥有独占输出区；两层最终复核不是内容认证或原子文件系统快照。
- **原 bulk 仍只接受单连续 extent**；原 1 KiB 路径/根检查及目录表前缀保持。没有既有产品调用方改用新方法，没有接 VFS 根或目录、启动切根、Shell、安装、用户 ABI、权限放宽、登录或任何 ELF 测试/执行入口。QEMU 独立测试树有临时 `xextent` 普通资料客户端，不进入生产映像。盘内样本只是合成普通二进制字节，不是可执行文件。

## 验证与保全

- `build-initial.log`：默认 `all check iso live-usb`；`cut.log`：禁用 ext4 的 `all check` 因裁剪不含方法；两者产物摘要独立。正式两固件 `stock-*.log` 的 cold/reset 均通过，14 张原始帧；这条原版 smoke 使用自己的写后恢复夹具，不混计下面的只读矩阵。
- `host-exact.log`：49 组读条件、原 1 KiB/根检查和原 bulk 对分段文件仍拒绝，19 个 I/O 位置逐个注入失败；末次读取换成另一有效 FS UUID 也清零。`adapter.log`：实际 C 适配器对第二块失败、晚期 GPT 拒绝都不发布，旧目录提供者没有新表尾仍可用。
- `bios/` 与 `uefi/`：各 10 次独立顺序测试，完整 QMP 原始样本、COM1/COM2、启动参数、错误输出、实际 PNG、逐盘整盘 SHA-256。正例包含非相邻正序和物理逆序，4,097 字节 / 8,192 字节、Virtio 和 AHCI、原连续形态。局部重叠、孔洞、未初始化、未分配、短容量、第二物理块故障都拒绝，实际报告及缓冲已清。临时 HDD 是可写设备，客体记录中写次数/字节/flush 均为零、每盘关机后 SHA-256 不变。`audit-final.log` 独立核对原始 QMP 和每帧；另外保全各固件私有 checkpoint。
- 首轮 `host-first.log` 保留。夹具命令少一个八进制位，把普通文件写成 FIFO，e2fsck 报错后更正；更正夹具由 e2fsck -fn、debugfs stat/blocks/dump 双重核对，原始两个普通文件数据保持。另外保留 `host-regression-script-failed.log` 中扩充宿主旧接口验证时的暂时缩进错误。没有用后续通过覆写异常。

## 复现

在精确生产源码检出中准备恢复工具链、固定缓存、e2fsprogs 和 Python Pillow。E 是解包后的 records 路径。
```sh
make --jobserver-style=pipe -j3 all check iso live-usb
bash "$E/host.sh"
bash "$E/adapter.sh"
make smoke-bios
make smoke-uefi
python3 -B "$E/stock-screens.py" build "$OUTPUT/stock"
make --jobserver-style=pipe -j2 BUILD=build/without-ext4 EXT4_PROBE=0 all check
# 只在隔离的同提交测试工作树，不提交钩子：
python3 -B "$E/instrument.py" "$E/probe.h"
make --jobserver-style=pipe -j3 all iso
python3 -B "$E/guest.py" build "$OUTPUT/bios" bios > "$OUTPUT/guest-bios.log" 2>&1
printf 'guest_exit=0\n' >> "$OUTPUT/guest-bios.log"
python3 -B "$E/guest.py" build "$OUTPUT/uefi" uefi > "$OUTPUT/guest-uefi.log" 2>&1
printf 'guest_exit=0\n' >> "$OUTPUT/guest-uefi.log"
python3 -B "$E/audit.py" "$OUTPUT"
```

未验真机、KVM、VMware、通用 ext4 或并发介质变化。3A 和生产根卷没有关闭。
