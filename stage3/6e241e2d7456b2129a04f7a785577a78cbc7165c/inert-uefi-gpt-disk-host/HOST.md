# 3A·布局 A：GPT + FAT32 ESP + ext4 的无引导内容宿主试验

2026-12-28，主仓 `6e241e2d7456b2129a04f7a785577a78cbc7165c`，Linux x86-64 私有容器、普通用户。**仅验证几何和读回，不是整盘制备命令、安装、引导、部署批准或系统验收。** 只创建临时普通文件；无设备、挂载、固件、PE 程序、计划、凭据或封装记录。无图形会话，无截图。测试脚本在存档维护，主仓未改动。

## 复现

使用 Rust 1.85.1、Python 3、dosfstools 4.2、mtools 及已校验的 Debian e2fsprogs 1.47.2 独立解包目录（含同版 usr/lib/x86_64-linux-gnu 依赖、usr/sbin 下的工具和 etc/mke2fs.conf）。让 rustc、python3、fsck.fat、mdir 和 mcopy 位于可信 PATH。使用干净主仓及私有临时目录：

```sh
bash run.sh "$MAIN_CHECKOUT" "$E2FS_PREFIX"
```

同一份未改动的 `src/kernel/partuuid.rs`、`src/kernel/ext4_probe.rs`（含 `src/resources/root_readback.rs`）分别用优化 2、z 和溢出检查编译。两个档独立创建文件；完整日志 SHA-256：`13be513ff9a96097059be9008d8b737e71504d15a7dacd9d0a6d47c9742376ec`。一次运行，两档均通过。

## 约束与结果

- 测试限定 262144 × 512 字节，GPT 主头/表为 1、2–33，备表/头为 262111–262142、262143；可用区 2048–262110。保留第二阶段 62 MiB ESP（2048–129023），固定 64 MiB ROOT 起点范围为 129024–131039；若同时选 1 MiB 对齐，唯一能放下的是 129024–260095。旧 DATA 起点 133120 不可用。此为小盘测试约束，**不是默认部署几何**。未使用扇区 34–2047 与 260096–262110 均为零，无安装标记扇区或语言设置。
- 测试的磁盘 GUID、ESP PARTUUID、ROOT PARTUUID、ext4 UUID 四项是分别写明的合成值，非真实授权。脚本拒绝非精确几何、未对齐/越界、零/全 FF、重复标识或 GPT 类型值混作标识，共 37 项/档。此计数是测试端约束，不是内核功能。GPT 采用混合端序，ext4 UUID 保持原字节序；分区属性为零。
- 从两个全新单链接普通文件组装稀疏目标，0400、单链接、134217728 字节，重复创建被拒绝。独立逐字节比较两分区与各自源文件，核对两表一致、主备头和分区表 CRC、间隙和文件结束。关键日志：`header=1 CRC=311e1d69`，`header=262143 CRC=bc9bff37`，`table=2/262111 CRC=51b3b4db`。每档扫描 5 次共 25 个元数据读取请求：整表、两项 PARTUUID 各命中一次，另外用磁盘 GUID、文件系统 UUID 查分区均得到 Missing 且报告清零。
- FAT32 仅含 `EFI/BOOT/README.TXT`，不是可执行文件。双 FAT、备份 BPB、FSInfo 一致；`fsck.fat -n` 报 `3 files, 5/124896 clusters`，mtools 从整盘分区偏移列目录并完整取回文本。ESP SHA-256：`1e5fc5355c3631b6c7fbb21c6aefc82b5c66c23d192f2a2504e65d6c955a94ae`。
- ext4 仅含空 /home、/root 和 sample.txt。使用 4 KiB 块、256 B inode、4096 个 inode 的无日志窄档，`e2fsck -fn` 报 `13/4096 files ... 264/16384 blocks`。源文件和由 GPT 查得的 ROOT 区段都由原内核同源读端核对模式、0:0、UUID、目录和正文；两者均拒绝错误预期 UUID 或文本。未验证正式系统清单及所有角色。
- 两次独立格式化不要求 ext4 元数据可重现；各档写后读回、外部只读检查后整盘哈希保持不变。优化 2 的 ROOT / 整盘 SHA-256：`f969cda239740ce33376dcebcadbf6bfc08e0193352ed80032ea740a0ada6e32` / `561bee23787d2ec1ae7b239a596ee20d58802ab21ce17aca3c8246316f0a225f`。优化 z：`88ca9b5840ca324b97f4b3307b840d2cec343667a8936b2e0f8adae6e856c1b8` / `dbd6f23da2e23ab57a609b0bb8f7ed7bb7b52b690c671211157fd7b5792e3810`。

## 集成侧独立复跑

重新拉取同一 Git 提交，按 `run.sh` 从零制作另外两份无引导内容的普通样本，分别在优化 2、z 重新运行。每档 5 次扫描与 25 个元数据读取，两项负查询均为 Missing 且报告清零；主备 CRC 与上表一致，两个档的 FAT32/ext4 和精确区段核对均通过。完整复跑日志 SHA-256：`61634af167127bbb51904c28832436aae0b4ece7b03663261913788068865feb`。不纳入任何镜像或生产输入。
