# Meridian OS 3A-3：已绑定 ext4 根的受限只读目录

底座本地 `7f5eca1fff6eb584a7447c987fa5209820ce6748`、树 `7e64fe1866721b7a599ab773c5d5c3213bef5e8b`，与主仓 `8e942eaaba63d2dda001273aedae33ce39540ae7` 同树；最终提交与源码树见 `source.txt`。日期 2026-12-23 UTC。隔离 x86-64/QEMU Q35 TCG 单核 256 MiB，SeaBIOS/OVMF，采用 Makefile 的固定校验缓存与离线 e2fsprogs。所有实际介质都是新建临时普通文件，不接触物理设备。

## 行为边界

- `open_dir_path` 已绑定试验根时使用 ext4 可选目录方法复核 PARTUUID、FS UUID 和卷清单。未绑定仍用原有 RAMFS/FAT32 路由；缺失目录提供者返回不支持，不回退，不合并，不列合成挂载清单。改动只在已有 VFS 目录 ABI 的实现和 EXT4_PROBE 可选尾；旧文件、根候选、默认启动、Shell、安装器及用户态 ABI 不变。
- 原 ext4 单组无日志白名单不变。按已核对的路径定位单块目录；祖先要求 other+x，目标 other+r+x。检查 `.`、`..`（根指向自己、子目录指向实际父 inode）、单块目录 CRC、记录、inode 与块位图。合法空目录的 `..` 可以填满校验尾之前的记录区，只在新目录路径允许，不改变旧文件或根诊断。
- 返回最多 32 个直接子项，只有 inode CRC 与实际类型都匹配的常规文件和目录；不返回点项、符号链接、伪造权限、缩短名称或部分清单。不遍历列表中子项的内容或 extent。已打开快照不再接触介质，沿用独立目录槽、owner、不可复用代次与 EOF/越界；坏介质/卷身份失败只撤销绑定的后续磁盘视图。
- 不是生产根切换、身份认证、完整 ext4 读写/通用挂载或用户态权限裁定。配置保持 `EXT4_RUN_SAMPLE=0`；没有读取后执行文件、侵入、修复或真实磁盘测试。

## 证据

最终 SeaBIOS 与 OVMF 各通过 4 次真实来宾启动，共 1972 项来宾断言、8 张专项实际画面；逐盘客体写次数/字节/flush 均为零，关机后（正例的明确宿主更名已恢复）摘要逐盘一致。迭代阶段没有增加任何块操作。原版双固件 smoke 独立通过并保留 14 张图。

| 覆盖 | 记录 |
| --- | --- |
| 最终源码默认与禁用 ext4 构建、文件摘要、无外置测试钩子 | `environment.log`、`production-exact.log`、`products.sha256`、`static.log`、`cut-control.log` |
| 正常未插钩双固件冒烟，保留正常冷启与 reset 截图 | `stock-smoke.log`、`stock-smoke/` |
| e2fsprogs 夹具，54 项目录/守卫测试，17 个读取位置逐点 I/O 故障，末次 superblock 失败 | `dir_fixture.py`、`parser.py`、`parser-exact.log` |
| 末次 GPT 失败不发布，旧表没有目录尾时不读取磁盘 | `dir_service.c`、`dir-service.log` |
| 已有 VFS 30,000 轮、旧根检查 394 项、单文件 49+5、嵌套 78+4、8 KiB 55 项 | `legacy-vfs-host.log`、`root-legacy.log`、`legacy-file_host.log`、`legacy-tree_host.log`、`legacy-bulk_host.log` |
| 实际双固件目录用例、前后整盘哈希、块统计、实图 | `guest-final/`、`guest-final.log`、`audit-final.log` |
| 可复现外置测试镜像 | `instrument.py`、`client.inc`、`fixture.patch`、`fixture-exact.log`、`fixture.sha256` |

QEMU 中设备是可写的临时文件设备（Live ISO 自身只读），由 QMP 验证客体写次数/字节/flush 为零。正例在 QMP **暂停** 时，仅由宿主在独立临时文件内更名一条已知目录记录且更新其 CRC，旧句柄继续看到原名字，重新打开才看到新名字，关机后恢复初始 4 KiB 并独立核对整盘摘要。该有意宿主改动单列，不计为客体写入；其它负例仅启动前制作。保留读故障、类型错误、拒绝回退与独立 RAMFS 快照检查。

初期 `contains` 引入 freestanding `memchr` 链接错误（生产 `build.log`、宿主 `parser-first.log`）。其后宿主从真实空目录查出 `..` 合法填充场景，原失败 `parser-verified.log` 保留；开发冒烟主动停后用最终源码重跑，记录 `development-smoke-interruption.log`。最终成功记录未覆写失败记录。

## 复现

准备项目既有工具链、e2fsprogs、Pillow、QEMU/OVMF 和固定缓存。E 为解包记录目录。

```sh
make --jobserver-style=pipe -j3 all check iso live-usb
bash "$E/parser.sh"
bash "$E/dir_service.sh"
bash "$E/reproduce.sh" "$E" host
bash "$E/host.sh"
bash "$E/smoke.sh" "$OUTPUT/stock-smoke" build
# 在单独的相同提交检出中：
python3 -B "$E/instrument.py" "$E/client.inc"
make --jobserver-style=pipe -j3 all iso
python3 -B "$E/guest.py" build "$OUTPUT/guest"
python3 -B "$E/audit.py" "$OUTPUT/guest"
```
