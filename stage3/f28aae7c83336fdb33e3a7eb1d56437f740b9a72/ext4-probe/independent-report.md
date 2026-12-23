# Meridian OS 3A-3：受限 ext4 根目录只读诊断

2026-12-23（UTC+08），Linux x86-64 容器，QEMU 10.0.13 Q35、单核 TCG、256 MiB、无网卡，使用原版工具快照 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的预取缓存，仍由主仓 Makefile 逐项校验。未使用 KVM、VMware、实体盘或真实用户数据。

**受测源码。** 父提交 `43bf5073a98bf8cf0a2bf6cd850bc2ffebe752d9`，树 `4781a0e86a29108d7db9e7bc089219eea6966377`。初版功能提交 `c645ec2eab9e0febf8427355023189603029c825`，树 `e27eb99a83caad68c7f30decf7275abd08e2f9ea`。正式显示修正提交 **`3f1a6f48cb3029f03cc12b22b8db8331cd412dd8`**，树 **`ea168460dc9a7fcc76e6908d74656cacf8ab27f3`**。最后一项只将输出的 `block-size=4096` 改为 `bs=4096`，避免 1024×768 VBE 下最后一个数字折行。若合入其他并行工作产生新 SHA，按源码树、`display/environment.log` 的 14 个逐文件摘要和集成记录复核，勿将不同树的测试混作同一场运行。

## 可用范围

`disk ext4 d4c3b2a1-f6e5-4231-98ba-dcfefdfcfbfa` 按完整 GPT PARTUUID 读取目标文件系统 UUID、块数、块大小和根目录 inode 2 记录的 32 位 UID/GID 与四位八进制权限位。只用现有已验证的存储枚举与 I/O，诊断接口不提供写入、刷盘、修复、回放或长期句柄。软件静态模块 `EXT4_PROBE` 可单独裁剪；它按版本依赖存储模块，并在完整分区快照再次核对通过后才发布结果。

- 原 `disk partuuid GUID` 仍可精确查询 4 × 128 项。ext4 诊断只接受清单合计不超过 16 个已用 GPT 分区，限定 Linux filesystem data 类型。仅在此候选类型中比较第一个 4 KiB 块内带 ext 系列魔数的文件系统 UUID，不承诺检查 MBR、其他分区类型或没有枚举的硬件。
- 限干净、单块组、4 KiB 块、256 字节 inode、64 字节组描述符，特性精确为 `filetype extent 64bit extra_isize metadata_csum`。块 0–3 为超级块、组描述符和两张位图，inode 表从块 4 开始。只检查一个直接 extent 上的一个根目录块，含 `.` 和 `..` 至多 64 条有效记录，不接受重复的子 inode 或空记录。检查 CRC32C、分配状态、计数、范围和根目录结构，不跟随子项。一般默认 ext4 或带日志的卷均拒绝。
- **不代表** VFS 已挂载、系统根卷已就绪、已检查所有文件或用户授权；无 ext4 文件读写、日志恢复、安装器迁移或根目录切换。CRC 仅检错，不提供真实性保障；固定设备与同步 BSP 假设不防御恶意设备和并发修改。本增量不勾选 S3-DISK、S3-VFS 或整个 3A-3。

## 结果

完整原始交互、QMP、双串口、生成命令和验证脚本见 `ext4-probe-validation.tar.gz`。以下路径以解包根目录为准。`display/` 是**最终修正版**；`final/` 是**先前 c645ec2** 的独立记录，名称沿用运行当日目录，不混并统计。

- **最终修正版**：默认、`EXT4_PROBE=0`、`SHELL_TOOLS=0 INSTALLER=0` 三组干净配置，均完成 `make --jobserver-style=pipe -j2 all check iso live-usb`；逐组核验 6 项构建产物和链接映射。默认普通 PE 371712 字节、Live PE 809472 字节，仍低于 Legacy 打包上限 1031680 字节。主仓默认宿主程序及 23 项 Python 测试通过；缺工具组按原 Makefile 省略完整 Shell 宿主测试。两种非法配置如预期拒绝；新三语文本中的非 ASCII 字形均已有覆盖。
- 宿主 C ABI 对生产 Rust no_std 解析器 **394 次**输入及 5 项指针/回调检查通过。含 e2fsprogs 离线原始样本、32 位属主、0/1/7/8/32767/UINT32_MAX 扇区界限、15/16 个同类其他分区、每一读取点报错、读中更换超级块、64/65 项目录、三组特性 96 个逐位翻转、192 个单比特错误、重算对应 CRC 后的结构和分配异常。每次错误均检查有效报告清零和前后保护字节。另用生产 Rust 模块注册表与 C 适配器、模拟只读提供者验证错误清零：成功读取后最终清单不一致仍不发布，空回调结果、I/O 错误、依赖缺失、旧版存储表、持有引用时拒绝停止、卸载再启动均符合预期。见 `display/host.log`、`display/service.log`。
- 原版 `make smoke-uefi`、`make smoke-bios` 在默认配置均通过，14 张实际帧。**原版 smoke 有意写读并还原独立 2 MiB 临时测试盘，不计入下面的零写矩阵。**
- 最终修正版定向双固件 **30 次 Live ISO 启动、52 个文件硬盘挂接实例**；SeaBIOS/VBE 1024×768 与 OVMF/GOP 1280×800 各 15 次。所有测试硬盘的 QMP 统计均为 0 次写入、0 写入字节、0 次刷盘，QEMU 退出后整盘 SHA-256 与开机前一致。每台虚拟机单独创建文件，测试盘不使用 snapshot 覆盖层。统计不含 UEFI 私有变量副本。定向矩阵 72 张 QMP 帧，另有上述 14 张 smoke 帧；均按原始像素无损转 PNG。
- 旧候选另存 56 次定向启动、74 个挂接实例、68 张定向帧及 14 张 smoke 帧。与新版分开核验；覆盖单独隔离的坏卷、控制器与裁剪分支。`dev/` 的开发记录不计入正式统计。

| 最终修正版目录 | 实际检查 |
| --- | --- |
| `display/guest` | 同一 PARTUUID 分别出现在 Virtio 与 AHCI；离线样本卷的根目录分别读出 `70234:80000 0750`、`0:0 0755`，与 `debugfs -R 'stat <2>'` 一致。串口与 PS/2、大小写、缺参、全零、磁盘 GUID、英简繁帮助与窄屏实际画面。 |
| `display/checks/*-mixed-*` | 每种固件一轮三盘 16 分区，逐一执行 PARTUUID 查询和只读诊断，分别保存每项读前读后统计和画面。2 个正确卷返回记录；脏标记、需要恢复、附加特性、超级块/组描述符/位图/inode/目录校验损坏、重算校验后的错误点项、越界 extent 和卷容量、普通默认 ext4、带日志卷、ESP 类型合计 14 项均无根候选。 |
| `display/checks` 其他 | 分区 GUID 重复、不同分区有同一文件系统 UUID、主备 GPT 不符、未支持控制器、无磁盘、目标 inode 表或其他候选分区首块发生 QEMU blkdebug EIO 均无根候选；16 项成功，17 项及 512 项拒绝，原精确 GPT 查询仍能找到第 512 项。 |
| `display/without-probe`、`display/without-tools` | 单独裁去 ext4 后原 GPT 查询仍可用；裁去 Shell 工具则两条命令均不存在。 |
| `display/smoke` | 冷启动、复位、PS/2、TTY、目录隔离、原有标记盘往返、故意触发的受控 #UD。 |

**读取计数量化。** `io-audit.py` 按整盘块统计对照读取字节。每次标准 GPT 扫描每盘只读 67 个 512 字节扇区（保护 MBR、两份头、两份条目数组），即 34304 字节。精确查询命中后进入诊断，清单 17 项或 512 项时每盘增量均为 68608 字节，两轮 GPT 检查之外没有文件系统块读取。混合组的脏标记、需恢复、附加特性和超级块损坏只额外读取目标首块；正确卷则额外读取本卷 7 个块和其余 14 个同类型分区的首块。这里只核对读量，未将字节数当成设备 LBA 跟踪；具体块号另由宿主回调记录。

## 保留的开发问题

工具准备时首次 `source env` 错误解析为系统二进制，改为指定路径；初次缺 libss2，按 Debian 包校验值补齐。`initial-sample.log`、`libss.log` 留存。最初 freestanding 对象检查发现 Rust 切片引入 memchr/memcmp，改用有界迭代；首次构建的诊断函数名与现有磁盘管理器重名，改为 `os_disk_visit_partition_v1`。首次文本检查缺「型」「異」两个点阵，改用已覆盖表达。见 `dev/` 与 `display/static.log`。工具版本探测时 `lld-link /version` 不被接受，改用 `--version`。首版外部审计误把裁剪控制组也当成会执行 sched 的标准矩阵，已保留原断言和失败日志，只对控制组改核实际发出的命令，不放宽存储或零写断言。旧候选 VBE 原始折行和新版改正均留有截图。

## 复验入口

在匹配源码树的干净检出执行，E 指向本包解压目录，OUT 指向新的非源码目录。需要项目固定工具链、QEMU、匹配 OVMF、Python 3.11+、Pillow、e2fsprogs 1.47.2。离线 `mke2fs` 只在临时目录内新建普通文件；`e2fsck -fn`、`dumpe2fs -h`、`debugfs -R` 只读交叉验证。样本内部时钟和 UUID 为测试固定值；并非用户标识或本机时间。

```sh
bash "$E/build.sh" "$OUT" default
bash "$E/host.sh"
bash "$E/service.sh"
bash "$E/smoke.sh" "$OUT/smoke" build/default
python3 -B "$E/guest-display.py" build/default "$OUT/guest" virtio ahci
bash "$E/checks.sh" "$OUT"
bash "$E/controls.sh" "$OUT"
(cd "$E" && sha256sum --quiet -c CONTENTS.sha256 && python3 -B audit.py && python3 -B io-audit.py)
```

已预取工具快照时，可将固定 SHA 的缓存目录作为 `build.sh` 第三个参数、`controls.sh` 第二个参数传入；仍按主仓原哈希清单校验。旧版分场景矩阵使用 `matrix.sh` 和 `guest.py`。绝对工作区、工具缓存与临时目录在归档文本中以占位符代替；不打包构建产物、下载包、固件或磁盘样本。
