# Meridian OS 3A-3：只读 GPT 分区标识诊断
主仓 `02d04b1ab29188164ffaa3765eaf3a95b5448a81`，集成树 `4781a0e86a29108d7db9e7bc089219eea6966377`。集成含 3A-2 早期 ELF。干净 all/check/ISO/USB、两链 smoke 均通过，另重跑满表、首尾重复和读错共 6 个双固件场景，各盘摘要不变。原版 42 组及代表性 PNG 对应下列独立 PARTUUID 树；集成结果见 `integration-root-matrix.log` 和包内 combined/。

2026-12-23（UTC+08），本地受测提交 `ef3b20fd517bfa14eb572ba435933a478450ef33`，源码树 `03536864307b82e009c960135f8f8102dd4eaf8b`，父提交 `31d0b7574ceeae1ca331552a3fcb9d06f6d4e291`，父树 `abcfb216b0eb424317819a862cb29fa887a2c906`。若集成时生成新提交，请按树和 `environment.log` 中的 14 项逐文件 SHA-256 对照。完整记录在 `evidence.tar.xz`，下列子目录均相对于解包位置。

## 结论与范围

`disk partuuid` 只读列出 GPT 磁盘 GUID、分区号、PARTUUID、起始 LBA 和扇区数。列表只显示前 16 项，超出时注明总数和截断。`disk partuuid d4c3b2a1-f6e5-4231-98ba-dcfefdfcfbfa` 在全部条目中精确查询，并显示分区类型 GUID。磁盘号只是本次展示位置，输入必须是完整非零、非全 F 的 8-4-4-4-12 十六进制标识。不把磁盘 GUID 当成分区 ID。

诊断限单核 BSP、启动时 PCI 段 0 的存储清单、支持刷盘的 transitional Virtio 和直连 AHCI ATA、512 字节扇区、最多 4 盘，每盘最多 128 个 GPT 条目。标准位置的 GPT 1.0 主备头与两份 128 × 128 字节数组必须相符；核对保护 MBR、头与表 CRC、条目范围、重叠、磁盘及分区标识冲突。普通 MBR 不合成 GPT 标识。未识别磁盘、PCI 控制器不受支持、超限或读错都不返回部分候选。这个范围不包括 USB/其他总线、热插拔、恶意设备、4Kn 或未枚举硬件。CRC 只检错，不提供真实性保证。

**这不是系统根卷挂载或 3A-3 验收。** 不识别分区中的系统目录，不切换根目录，不引入新盘面格式，也没有实现 ext4、持久 UID/GID、VFS、用户态授权或自动挂载。命令只在当前受控的内核 Shell 手动触发，不能据唯一匹配推断可启动性。无实际安装、升级、磁盘修复或迁移；未触及宿主块设备。未验证 KVM、VMware 或真机。

## 复验结果

- 干净检出，Linux x86-64 容器，Rust 1.85.1，Clang/LLD 19.1.7，QEMU 10.0.13 Q35 单核 TCG 256 MiB，无网卡。用主仓固定 GitHub raw 工具快照 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的预取副本，逐文件经原 Makefile 校验。默认、`SHELL_TOOLS=0 INSTALLER=0` 以及 `AHCI=0 INSTALLER=0` 均通过 `make --jobserver-style=pipe -j2 all check iso live-usb`。三组六种共 18 个构建产物核对摘要。默认五项宿主程序，裁剪组按 Makefile 省略完整 Shell 宿主测试，均通过 23 项 Python 测试。见 `final/source-and-build.log`、`final/build-*.log` 与 `final/check-*-v2.log`。
- `final/host-v2.log`：生产 Rust no_std 解析器按 C ABI 运行 682 次扫描和 8 项参数检查。覆盖空、短、错位、超大长度、各字符位置错误、回调重入、10 个读取点分别失败、极值 LBA、主备损坏、孤立 GPT、无效 MBR、保留属性、同盘/跨盘/磁盘与分区冲突、未命中、256 组确定性随机标识与范围及对应的 256 个单比特损坏。所有返回错误的有效报告缓冲区均清零；宿主最小/极大容量测试为扇区回调，不代表驱动可接管这些盘。
- 默认配置两个原版 `make smoke-uefi` 和 `make smoke-bios` 均通过，见 `final/smoke/`。包括双固件冷启动与复位、TTY/PS2、调度、内存、预期异常和原有 2 MiB 标记副本的写读还原。**该往返测试有意写临时盘，不计入下方只读矩阵。**
- 原版镜像定向测试 **42/42 次启动**（40 次 Live ISO、2 次独立合成 S2 硬盘启动）。SeaBIOS/VBE 1024×768 与 OVMF/GOP 1280×800 各 21 次。共 84 个虚拟硬盘挂接实例，每个均以 QMP 校验开机后与交互结束时写操作数及写字节数为 0，QEMU 退出后再比对全盘 SHA-256，无变化。只统计测试硬盘，不包含 UEFI 独立临时变量盘。辅助脚本只以独占新建方式生成临时文件。正式证据 66 张 QMP 实际画面（含 14 张 smoke），PPM 无损转为 PNG。见 `final/audit.log`、各组 `*-proof.json`、`*-qmp.log`、双串口和截图。

| 场景（每项两种固件） | 关键事实 |
| --- | --- |
| `diagnostic/virtio`、`ahci`、`many` | 同一合成 ID 随磁盘从 vd0p128 变为 sd1p128，跨控制器不依赖枚举号。串口与 PS/2 一致，英/简/繁帮助与错误可读。单盘 128 项时精确匹配不受显示数限制。 |
| `full/full`、`last-duplicate` | QEMU 各接 4 块 Virtio 盘，每盘 128 分区。列表 16/512；精确查询能找到 vd3p128（第 512 条），进入旧菜单并 Esc 返回后结果不变。若第 1 和 512 条使用同一 ID，列表和精确查询均报重复，无部分输出。 |
| `diagnostic/io-failure` | 第一盘含匹配项。第二盘在 LBA 262111 的备份数组读取由 blkdebug 注入 EIO；QMP 记录 BLOCK_IO_ERROR，内核记录 Virtio 完成错误。首轮和再次查询均无候选，RAMFS 和调度继续工作。 |
| `diagnostic/duplicate`、`bad-backup`、`bad-id`、`overlap` | 第二盘分别与第一盘重复、备表损坏、分区 ID 全零、分区范围重叠。即使第一盘已匹配，也不发布结果。 |
| `diagnostic/too-many`、`modern`、`unknown-controller`、`readonly`、`dma-blocked` | 5 盘、现代接口专用 Virtio、未支持的 NVMe、只读 Virtio 后端、直连 DMA 被阻止。均报告清单不完整而非唯一匹配。只读命令不等于支持只读 Virtio。 |
| `diagnostic/empty`、`missing` | 无硬盘、普通 MBR 加零盘：无 GPT 条目，精确查询无结果。 |
| `diagnostic/installed`、`live-old` | 临时合成的既有 S2 形状：Legacy MBR 或 UEFI GPT、同版启动组件、FAT32 DATA 哨兵文件、简中设置。从盘独立启动后读出原文件和语言，Live ISO 接同样的盘保持 RAMFS，不能读取盘内哨兵。仅验证兼容，不代表执行过安装器。 |
| `without-tools/`、`without-ahci/` | 裁去工具时无命令、无解析器符号；裁去 AHCI 时，不忽略存在的 SATA 控制器后报告 Virtio 匹配。 |

`dev/` 保存基于父提交的初稿差异、构建、669 次宿主扫描及 4 次启动日志和 8 张画面，不并入正式统计。初查 `llvm-nm` 不可用，改用 GNU `nm -u`。修正了初版简体提示中缺字库覆盖的两个字，最终检查无缺字。初版构建后的**外部**检查误要求优化后的二进制保留命令完整字面量；默认和无 AHCI 组的原始断言失败见 `final/build-*-status.log`。构建与标准测试本身通过，未修改正式源码或替换镜像。改为检查两个映像的命令帮助字串和链接符号，原 18 项摘要对照通过，实际 QEMU 调用另证命令有效。README、roadmap、design、bringup 已按范围同步；复查 decisions，未改 D-019/D-021/D-025 或勾选里程碑。

## 复现

在干净受测检出执行。E 指向解包目录，OUT 是新的树外输出目录；可设置匹配的 OVMF_CODE 和 OVMF_VARS。已预取同 SHA 工具时可向 build-v2.sh 追加第三个参数指向该缓存；省略则按主仓规则获取。需要 Python 3.11+ 与 Pillow。

```sh
git diff --check HEAD^ HEAD
for v in default without-tools without-ahci; do
  bash "$E/guest/build-v2.sh" "$OUT" "$v"
done
bash "$E/host/run.sh"
bash "$E/guest/collect-smoke.sh" "$OUT/smoke" build/default
python3 -B "$E/guest/run.py" build/default "$OUT/diagnostic"
python3 -B "$E/guest/run.py" build/default "$OUT/full" full last-duplicate
for v in without-tools without-ahci; do
  python3 -B "$E/guest/run.py" "build/$v" "$OUT/$v" "$v"
done
(cd "$E" && sha256sum --quiet -c CONTENTS.sha256 && python3 -B guest/audit.py)
```
