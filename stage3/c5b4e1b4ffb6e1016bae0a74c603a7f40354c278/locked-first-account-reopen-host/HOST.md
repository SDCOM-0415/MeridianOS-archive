# S3-INIT-4 前置：离线锁定记录跨宿主进程重开与元数据复核

2026-12-28。基线主仓 `0c3b1116d44f83c38aba7e80b0f5bee5d9a0fd0d`（树 `fc3c2c5fa9bca52babca417b569d9f0776300c1e`），候选树 `dea91a8a7ec18969a2fc93cff9da8a4e7b64367c`。差异仅 `src/kernel/ext4_journal/ordered/home/allocate.rs`、`docs/ext4.md`。非特权 Debian 13 x86-64 容器，Rust 1.85.1、Python 3.13.5、e2fsprogs 1.47.2。没有设备、挂载、QEMU、加速或图形界面，故无截图。

**结论：** 原版和候选均能通过现有离线服务在自建的带日志 ext4 文件中配置一条**锁定**首账户记录和空主目录；写进程退出后，新的只读宿主进程仍返回 `Locked(sample7)`。原版在拟写入的元数据与前一次已核验版本不一致时可能重新计算校验和并返回此状态。候选对真实采用的超级块、组描述符和两张分配图复用已有检查；发布阶段不分配，仅复核超级块。候选 352 个子进程用例符合预期，未增加正常卷读写量。未勾选路线图。

## 方法与范围

- 只编译原始 `first_account`、`meridian_slot`、`first_setup` 三库。测试适配器仅为本轮独占的新普通文件提供同步 I/O、受限的合成上下文和固定操作检查。使用 `first_setup::run` → `Service::create` → 记录槽准备、HOME 目录创建、根记录发布；读取用 `Action::Inspect`。不手写账户记录，不提供密码、凭据、启用信息、登录身份或普通文件写入能力。
- 每次新建 0700 私有目录和 0600 单链接普通文件。每卷 64 MiB，4 KiB 块、256 B inode、4096 inode，ext4 特性仅 `filetype,extent,64bit,extra_isize,metadata_csum,ext_attr,has_journal`，内部日志 4 MiB。用标准 `mke2fs` 格式化；预置目录通过标准输入导入，不落地输入包。生成时预定标识、时刻和目录顺序，保留 `lost+found`。不读现有镜像，不手动修补磁盘元数据。独立 HOME 的有效父目录是其卷根。
- 常规组先在临时目录制备空白样本，经 `e2fsck -fn` 检查，在宿主持久工作区创建字节相同的稀疏普通文件并同步、比对 SHA-256。每个动作由新的进程单独打开本轮文件，禁止跟随符号链接，核对宿主身份、长度、链接数，持排他文件锁；B 同时锁定两份文件。每次传输核对绑定、角色、文件身份和边界；写请求限固定三步，提交调用真实 `sync_all`。一个空的独占创建标记只防本次测试重复领号，不是凭据、部署核准或通用持久分配器。
- 创建进程已退出才进行只读复查。各进程不继承卷句柄，不传递账户对象、记录字节、写缓冲或授权；不同操作使用新的合成视图代次。只读进程的卷句柄没有写权限。外部读者 `debugfs` 检查目录成员、唯一 120 B 的 MFAC v1 全部字段、0:0/0600 记录、1000:1000/0700 空主目录及其 `trusted.meridian.home` 和创建号，B 的底层 `/home` 仍为空。12 份候选卷关闭后 `e2fsck -fn` 均返回 0，全部只读检查前后的整卷 SHA-256 不变。
- 故障组逐例新建临时文件，不续写、修复、重试或重新提交未确认的样本。已发写后的隔离在持锁时完成，记录的是最近写阶段，不能据此断言回滚。卷 I/O 计数不含制备、夹具空标记或外部检查。测试仅为正常进程关闭后重开和受控传输错误，不模拟实际掉电、扇区撕裂或跨卷原子提交。

## 结果

普通组每版各 52 例：A、B 两布局 × 记录与父目录 inode 共表/分表 × O2（溢出检查和调试断言）、Oz。每组检查空槽、创建、新进程只读重开、重复创建拒绝、已发布时只读 `Recover`、错误部署身份，B 另测缺独立卷拒绝。跨版逐行比对状态和 I/O 计数（去除 PID）相同。每版 8 次独立成功创建及重开，不把 52 例都计为新建。

| 布局 | 创建读块 | 创建写块 ROOT/HOME | 同步 ROOT/HOME | 重开只读块 |
|---|---:|---:|---:|---:|
| A 共表 | 971 | 75/0 | 24/0 | 124 |
| B 共表 | 1203 | 46/29 | 16/8 | 151 |
| A 分表 | 1070 | 84/0 | 24/0 | 136 |
| B 分表 | 1261 | 52/29 | 16/8 | 157 |

**原版失败与候选复测**：在新读入的计划副本上各模拟一次无关卷标读错（准备、目录、发布）或组描述符原校验字段读错（准备、目录）。原版 40/40 非预期返回 `Locked`，未将其算作成功验收。候选 16 次在首笔卷写前 `Rejected(Io)`，虽无卷写入，夹具号码已经消耗；24 次因较早阶段已写而 `Quarantined`。不增加读请求，不将拒绝原因改成空间不足。

**另 260 例传输和视图边界**：12 次 ROOT 或 B 独立 HOME 首读失败均未领号、未写、未刷；24 个屏障分别在真实同步后丢失回执，共 192 次；三步首次写后丢失回执共 24 次，三步清洁屏障后读回失败共 24 次，发布后视图失效 8 次。后四类合计 248 次全部隔离。两组故障合计 28 次卷写前拒绝、272 次卷写后隔离。

关键输出（节选）：

```text
B case=1 pid=29 Locked(sample7) reads=1203 writes=[46, 29] fsync=[16, 8] reserved=true quarantine=false fault=false
B case=2 pid=30 Locked(sample7) reads=151 writes=[0, 0] fsync=[0, 0] reserved=false quarantine=false fault=false
A case=201 pid=15 Err(Rejected(Io)) reads=157 writes=[0, 0] fsync=[0, 0] reserved=true quarantine=false fault=true
B case=203 pid=42 Err(Quarantined(Directory, Verify)) reads=850 writes=[29, 29] fsync=[8, 8] reserved=true quarantine=true fault=true
B case=124 pid=390 Err(Quarantined(Publish, Clean)) reads=943 writes=[46, 29] fsync=[16, 8] reserved=true quarantine=true fault=true
```

两目标（x86-64 Linux、UEFI）分别独立编译目录、记录槽、普通输出、记录槽加输出，8 组通过。两次将首次配置和普通输出混编均按预期被拒绝。无离线开关的 `ext4_probe.rs` 对象基线与候选逐字节相同（Linux `bfcc34288e02bf0565c182abf196effde4007e8df246f9fa8204721b55ba9c95`、UEFI `b097b646640a0b05de6b0a10e521574f52e206ca63c0cd79c0998eb61ddee78b`）。这不是整套默认镜像对照，也不是固件运行验收。

## 复跑

下列命令在独立测试脚本目录执行。指定基线、候选源码绝对路径，另给已核验 e2fsprogs 工具前缀（Debian trixie amd64 1.47.2-3+b12，含 `usr/sbin`、`usr/lib/x86_64-linux-gnu`、`etc/mke2fs.conf`；配置 SHA-256 `c998d64f9b58c2235186f8ee75ba602d1fdb2991d94695fd687ab0e8096b6727`）。只用自己的可写工作目录，不接受设备参数。建议 Python 3.11+，须有宿主及 UEFI Rust 目标库。仅 `normal --sparse-local` 在当前工作目录创建临时子目录，其余样本使用临时目录。首次或重复生成的新空盘摘要可能不同，比较的是每份盘关闭后的稳定性。

```sh
sha256sum -c SCRIPT-SHA256SUMS
old=$(mktemp -d)
new=$(mktemp -d)
bash build.sh "$base" "$old"
bash build.sh "$candidate" "$new"
python3 run.py "$tools" "$old" normal --sparse-local
python3 run.py "$tools" "$old" before
python3 run.py "$tools" "$new" normal --sparse-local
python3 run.py "$tools" "$new" after
python3 run.py "$tools" "$new" faults
bash compat.sh "$base" "$candidate" "$(mktemp -d)"
```

## 日志 SHA-256

仅列关键输出、结论及完整运行日志的摘要，不存盘文件、二进制、原始长日志或验证包。

- 初次几何与外部校验通过：`fa9929c5a863202c72ab512e075ec004faafae0c0c479599c9ce375a5f541f7c`，A 首次重开通过：`5a8de7d131ea800e4152c0e9c40a5ddb26e439d36dd955a28c1a6efff5323da6`。
- 初轮共表原版常规通过：`8b36c0d5180182beac6202434b8b0fd6b607a0f6dcde69a548d18a237c0a72e7`；20 次非预期成功：`ec79c06a632fb42eeb6be4b9b57a97a86a46e4fe54d9b8f05e55d4f38c92e91a`。扩展到分表后 40 次原版失败：`50a2f0f50f68d2a6030db007ab38a055ba38a6221f5c39168bc8ca8ad2b32bbe`；去除附加诊断后再现 40 次：`d6f9f641966dff5d106b59ef2849ff1e7084307e7ebc76b3c818ac0ca5df7501`。这些复跑未重复计数。
- 两版三档编译均通过，输出摘要相同：`69b28e29d101c97f4b9fa95b5b62bb5c34025006539bf692056c6f1f6d8f51de`。扩展夹具单独重编：`42f87fe8e17b153cf27dd43c3e14c02b1ce663c003d5fa9af428ad64cc2cd826`。
- 基线 52 项常规：`1cdcdc72709421c4efb7c9e598f73da584bb1c459611bb0bda0ce8d6829d2973`；候选 52 项常规：`125ad356e7a5cb94754882a78249cadae5674a5b4650f10b897d66c93616ef3c`，均通过。
- 候选元数据复测 40 项：`dc05ea730380e0ce5a1d4de66bc7e84bbcdf4683f76ef80d26acdbda84845652`；故障 260 项：`7e53742dd161a8546e76e14d7253ce3b51e36654d2d503af5a112b1618bee54a`，均通过。
- 独立编译兼容及预期拒绝：`66577722cd38e4b6ff46c87be07c4f95f233181a53e17a31aabf8323121d3614`；跨版统计和逐项比对通过：`91b939289196d772d7adf1bed8114ac49940701c50c4b85ca957ddb3b6e01660`。

**仍缺：** 该路径只供独立编译的离线、有内部日志的卷使用。已封存的 D-029 只读卷没有此写入入口；已安装系统仍缺相应的受信排他配置方、真实可恢复挂载与首次配置入口。锁定 MFAC 没有启用状态，不是普通用户登录、管理员授权、普通 HOME 写授权或来宾重启后读回的证据。没有测试凭据、交互式会话、Shell、用户程序或真实设备。

## 集成独立复核

已确认主仓提交 `c5b4e1b4ffb6e1016bae0a74c603a7f40354c278` 与冻结树一致。独立干净检出，编译 Linux 检查档、小体积档与 UEFI 库，重新制作合法的宿主普通样本。常规 52、读入不一致 40、I/O 或回执失败 260 个子进程用例全部通过。默认 `make all check` 通过（5 个宿主程序、23 个 Python 用例）；默认 EFI/BIOS、早期镜像与 Virtio 样本和既有已核构建逐字节一致。这不是实际来宾启动。

- 独立编译日志 SHA-256 `69b28e29d101c97f4b9fa95b5b62bb5c34025006539bf692056c6f1f6d8f51de`
- 常规 `06dcbd941602658bdae05a5cfb59174d61e121b3d5b84872ef7bbc14bea3c133`
- 读入不一致 `0d72783f8db4070df2659f6c641100cdba091277002f500e69aa27cd5a846c41`
- I/O 或回执失败 `1ab03e91f20df4d3b9019523c67c23d540f124fd6b70741c6b63dac838371a58`
- 默认构建及检查 `05da2e25cf40e2cb08c8a129f532b48cb04c67d716cf608ff69d82e22a0406b5`
