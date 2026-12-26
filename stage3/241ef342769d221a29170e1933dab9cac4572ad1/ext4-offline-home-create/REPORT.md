# 离线 ext4 首次 HOME 目录与直属普通文件创建

2026-12-26；主仓 `241ef342769d221a29170e1933dab9cac4572ad1`。本报告的干净复验以 `e04072e929dc23b5abfca810cc4f4d28fba2c216` 为父提交，候选树 `922b1bb90d13fc9e535bf860d0f80540be2c51f2`。后续叠加口令记录库的整合树 `4f6e434ce66a7992725b19aa20d92ebf24e915e7` 已另行复跑正常矩阵，11 个变更文件一致。下面的同名检查和对象比较明确对应前一候选树。

**范围：** 正常矩阵真实分配并创建 4 个目录、24 个普通文件，32 次另进程只读打开，32 次只读文件系统检查。另用新样本做 8 次同名重复创建，全部拒绝、零写入、零刷盘，逐次核对整份文件哈希不变。只代表离线新建事务，不代表实装挂载、账户发布、登录或阶段验收。

## 环境及隔离

- Linux x86-64 本地容器，Rust 1.85.1、Clang 19.1.7、GNU Make 4.4.1、Python 3.13.5、e2fsprogs 1.47.2、sfdisk 2.41.5。无来宾、无加速、无画面。未运行 QEMU、未接设备、未挂载、未使用现有磁盘或来宾镜像。没有执行写式回放、断电试验、异常介质或故障注入。
- 每盘为私有临时目录中新建的 28 MiB 普通文件，唯一 GPT 分区从 LBA 2048 开始，占 49152 个 512 字节扇区。每次访问固定分区边界，提供者核对文件类型、设备号、inode、单链接、长度和完整卷绑定。测试外层持独占锁，逐次检查 GPT 与分区外内容的 SHA-256。所有写操作均限于新建人工盘。只读复查用本轮临时文件，结束后回收。
- 授权检查是受控宿主提供者的接口契约，不是实际登录或设备授权。目录请求对应已指定的待提交标识；普通文件请求对应 1000:1000、特定 HOME 的 inode、代次和创建标识。每笔成功创建在读前和第一笔写之前各核准一次。首次账户服务本身、持久分配不复用的标识、受保护根卷账户库以及跨卷发布均未接入。

## 构建与回归

将补丁在父树 `bf685ed324c446d175c1f0cd27682709c68e591a` 干净检出后用 `git apply --index` 重放，核对 `git write-tree`、`git diff --cached --check`、11 个文件 SHA-256、文档相对链接和围栏。使用主仓固定并校验的工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。

```sh
rustc --edition=2021 --crate-type=rlib --crate-name=meridian_home \
  --cfg os_ext4_ordered --cfg os_ext4_home_create -Dwarnings -Cpanic=abort \
  -Copt-level=2 -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp \
  -Ccodegen-units=1 --target=x86_64-unknown-uefi src/kernel/ext4_probe.rs
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 check
```

省略目标参数另编宿主库，宿主驱动用 `rustc --edition=2021 -Cpanic=abort -Copt-level=2 -Dwarnings --extern meridian_home=…`。surface、boot-map、TTY、console、shell 和 23 项 Python 测试通过；其中带 `(test)` 的固件参数只是宿主单测。

同一 make 前缀分别构建普通 `build/obj/src/kernel/ext4_probe.rs.obj`、部署 `build/installed-root/boot/ext4-system.obj`、`EXT4_JOURNAL_CHECK=1 build/live/ext4_probe.obj`，最后再加入 `EXT4_DIR_DIAG=1 EXT4_RSC_CHECK=1 LIVE_RESOURCES=1 VFS_EXT4_DATA=1`。最终四组对象与原树均经 `cmp` 逐字节一致。

只开 `os_ext4_ordered` 时库编译通过，引用 HOME 接口按预期失败。单独选 `os_ext4_home_create` 或两个选项同时开再混入 `os_installed_system`、`os_ext4_journal_check`、`os_ext4_dir_diag`、`os_ext4_rsc_check`、`os_vfs_ext4_data` 之一，六组均触发预期编译拒绝。既有替换的 `os_ext4_recovery` 库只检查编译，不用于新建。

```text
a9601b71b737a9f609f77f4af39783c0e9891946d0283d2a28d636c5cf91d881  host rlib
fbfc4a860c9257f8b30b30a8875ee17c754fb79bc371bf50f4a6bc3cc5fb035e  UEFI rlib
747c7aa950da4c4f492c7a3694ba31a8e1be9560ceaf59e9bff3fba3b48b8c50  ordinary
3a8db57875d2d23eef6c8da28172aa5310613bc222f17aa2f8b234bfdafb8977  deployment
6908b6761004c5ff46f0316d432c9e52c4f3286cfd083c67e8aa6ca67e55e128  journal
a6a476198f41dca16f15fa4c2cc546c9b809040890497d604e106565781e0126  combined
```

## 人工盘及复读

```sh
sfdisk -q --wipe never --wipe-partitions never --no-tell-kernel gpt.img
sfdisk -J gpt.img
E2FSPROGS_FAKE_TIME=1798050328 mke2fs -q -t ext4 -b 4096 -I 256 -N 256 \
  -O none,filetype,extent,64bit,extra_isize,metadata_csum,has_journal,ext_attr -J size=4 \
  -E lazy_itable_init=0,lazy_journal_init=0,root_owner=0:0 \
  -U 394328af-fb7b-4318-bab4-99dc502336e8 -d - scratch.ext4
e2fsck -fn scratch.ext4
debugfs -R 'logdump -a' committed.ext4
e2fsck -fn result.ext4
debugfs -R 'stat /home/testuser' result.ext4
debugfs -R 'ea_get -f claim.bin /home/testuser trusted.meridian.home' result.ext4
debugfs -R 'cat /home/testuser/doc-1.txt' result.ext4
```

分区格式化输入由内存生成。A 的根卷仅预置 0:0、0755 的 `/home`；B 的独立 HOME 直接从卷根开始。两者都有标准 `lost+found`。两种规模分别为 256、512 个 inode；大 A 另预置五个根属主文件。主矩阵每盘通过 `home::create` 建一个目录，接着分别新建 1、4096、15、385、7、7 字节文件；检查最长 23 字节账户名、31 字节文件名和四次首字为 JBD2 魔数的二进制内容转义。驱动另起进程经 `home::lookup` 只读打开，先查空缺，随后每笔创建后重新查找。标准工具逐笔确认目录 1000:1000、0700、链接数 2，文件 1000:1000、0600、链接数 1，及八字节可信属性的完整小端值。每次核对全部已建文件内容、旧旁文件、父目录链接、空间计数、标签及全部变化块。

| 布局 | 目录 inode | 父子同表 / 分表 | 读块数（含只读打开） | 写块数 | 刷盘 |
| --- | ---: | ---: | ---: | ---: | ---: |
| A，256 | 13 | 4 / 3 | 1633 | 212 | 56 |
| B，256 | 12 | 5 / 2 | 1488 | 209 | 56 |
| A，512 | 18 | 6 / 1 | 1993 | 206 | 56 |
| B，512 | 12 | 5 / 2 | 1488 | 209 | 56 |
| 合计 | 4 个目录 | 20 / 8 | 6602 | 836 | 224 |

以上计数限独立库的回调，不计制盘、旁路标准工具和测试观测。每次真实 `sync_all` 后按代码逐页核对。第四次刷盘时读取正常提交窗口，`debugfs logdump -a` 在 28 次事务中均识别预期描述、目标和同序号提交。提交时目标原位仍为旧值，仅原超级块已置恢复位；日志中的超级块包含新计数及恢复位。最终清洁分区的全部变化块与预期目标加日志超级块相同。四份初始分区与 28 个正常终态均通过 `e2fsck -fn`。

```text
A   seq=1 inode=13 targets=[0,1,2,3,4,1049,1050] syncs=[1,2,10,11,18,19,28,29]
A5  seq=1 inode=18 targets=[0,1,2,3,4,1065,1071,5] syncs=[1,2,11,12,20,21,31,32]
B   seq=6 inode=17 syncs=[1,2,11,12,20,21,31,32]
B5  seq=3 inode=14 bytes=4096 mode=0600
PASS-HOME-CREATE
```

另取同样四档新建样本，各正常创建目录及一个文件，再按原有效请求各重复一次。重复请求的宿主文件句柄只读；在分配前即识别同名，保留原对象。4 次目录与 4 次文件均为 `Rejected(5)`（Duplicate），无写回调或刷盘回调，每次前后整份 28 MiB GPT 文件 SHA-256 相等。该组制盘、成功创建与打开不重复计入主矩阵。

```text
layout=A round=0 duplicate=Err(Rejected(5)) reads=50 writes=0 syncs=0 grants=1
layout=A5 round=1 duplicate=Err(Rejected(5)) reads=62 writes=0 syncs=0 grants=1
PASS same-name, no replacement
```

## 初版差异和证据摘要

最初 `checkout-index` 未刷新临时索引时间戳，导致 `git apply --check --index` 报 `does not match index`；核对文件与索引对象一致并刷新后正常重放。初版先扫描 inode 尾部，四档编译虽成功，但与原树对象哈希不同，普通对象为 `c6c6e9d9…`，原树为 `747c7aa9…`。恢复默认分支原有短路次序后，四档全部一致。随后加入分角色授权并在精确父树上重新编译和验证。未用这些开发轮次累加最终用例数。

以下为完整原始日志的 SHA-256；不存日志全文、可再生盘、二进制、中间文件、截图或压缩包。

```text
0066f56720e15ffa4b5338bcf8e7c4c28827146e64cf22074af16575dbe672fe  setup.log
438c512d898f405c3d8ffac4f35737d31f63ef366a3cf7e82a5071c7396931c6  compile1.log
ae80ce4e962a28633b1c88b8f84bb63aadc6e7efcc669dae42188a5de139fda9  compile2.log
a65f378dc0c2581e29a131d9fbd6945acf6dbc2b25bd267c6135c742ee2f940f  host1.log
69ec97d55594013c12088c19788fb30d2eb254693dd496987abc6cc8ba5db0fb  host2.log
8f7c964bcbb01d3d638cf45a561500e79a96823fb40440fbc5f0520370a2f4e4  reference-build.log
da38f047823a8f9499e5d389bf03b41069cc78c145a1bf44bf947668afb02544  initial-build.log
698052dd45e930374a5a566ca0d276cf3e36650d95da014f5344b3de059cf861  restored-build.log
ae80ce4e962a28633b1c88b8f84bb63aadc6e7efcc669dae42188a5de139fda9  compile3.log
54f5c7fd1484ca472bdf07046eb833139e5c02c902eb96190c96dc9267eb7f83  host3.log
485ba1d7a405663d390fdade85a1b5e688dcdb2d4bc77b83b31b6e07484d9e47  final-build.log
1863f65a9d8caf2a59137b59102abf15cad75175b05cbf9b69852b69523d5b8a  final-host.log
6142730e16ab600a1139f8f2a71eaeaac7b45429bcde9f0e26321dd15face1db  duplicate.log
```

## 主代理独立复验两棵精确树

在无共享硬链接的检出中核对原候选与叠加口令库的整合树。每轮分别新生成四个标准人工普通文件盘，重跑 28 次实际创建、32 次另进程只读打开、32 次只读文件系统检查，逐笔核对 GPT 分区外 SHA-256 不变；不是对同一批盘重新统计。两轮源文件摘要、宿主库与 UEFI 目标库摘要一致，各观察到 7/8 页正常提交日志，没有执行恢复或启动来宾。重复同名八次拒绝的结果只计在上面的宿主组，不算独立矩阵追加。

- 第一轮独立完整日志 SHA-256：`57481222c885d66113eb2dca428bb756578cee83c4a63dc9149ca33023966e7a`。
- 主仓最终整合树独立完整日志 SHA-256：`a398035793907128848aff2921a93dff20cc83d97cb230b5521070546a37f3bd`。
