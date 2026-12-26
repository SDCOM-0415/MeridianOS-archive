# 3A 子项：原生 Shell 前台循环与离线 HOME 单文件输出

2026-12-26 UTC；主仓 `3747e405709574919c7ce34917dac4ffeff7893e`。父提交 `7d3bdef1c5e1dfbd20791ccca0ef1c7208f21213`，父树 `9a2b64cf11ec439bf88c51307f3281716ac0583a`，实测候选树 `48dc02efc233139d7eebcaca23ab022662778367`。六文件补丁 SHA-256 `287f8a518bf6e1acc95e40c9e62ed7dccb7c111efdadfcce1d56b19463be5fcf`。

**范围。** 宿主通过真实的 `msh_start_v1`、`msh_run_v1`、SDK 解析器和完整的 Shell 回调调用独立 Rust 输出库，在自建普通文件盘内实际提交 ext4 文件，结束进程后另用标准工具读回。主矩阵 A、B 共 28 次输出提交（20 次走 Shell，8 次直接校验字节边界）、84 次拒绝或放弃。另做双写者先后提交、失败隔离、MFAC 组合检查，不把它们或开发轮次重复计入主矩阵。

这是宿主文件服务接口和盘上格式测试。授权、流和进程调用由受控宿主适配器提供，不是来宾凭据或登录。没有执行目标 ELF、启动来宾、挂载、访问设备、修改默认 `mrdsh`、改变 D-028 或验收已安装系统。无 QEMU、无加速、无图形输出，不附截图。

## 环境与构建

本地 Linux x86-64 隔离容器。Rust 1.85.1，Clang 19.1.7，GCC 14.2.0，Python 3.13.5，e2fsprogs 1.47.2，sfdisk 2.41.5。单工作树在精确父树与候选树之间重放，核对 `git apply --check --index`、`git apply --index`、`git write-tree`、`git diff --cached --check`、各文件 SHA-256、文档的 11 个相对链接及围栏。没有运行全量系统构建或整机回归。

```sh
rustc --edition=2021 --crate-type=rlib --crate-name=meridian_home \
  --cfg os_ext4_ordered --cfg os_ext4_home_create --cfg os_ext4_home_output \
  -Dwarnings -Cpanic=abort -Copt-level=2 -Cno-redzone=yes \
  -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1 \
  --target=x86_64-unknown-uefi src/kernel/ext4_probe.rs
rustc --edition=2021 --crate-name=parse --crate-type=lib --emit=obj \
  -Dwarnings -Cpanic=abort -Copt-level=2 -Cno-redzone=yes src/user/shell/parse.rs
clang -std=c17 -Oz -Wall -Wextra -Werror -mno-red-zone -Isdk/include \
  -Isrc/user/shell -c src/user/shell/loop.c
```

省略目标参数另编宿主库。SDK 的 bytes、decimal、start_data、start_pack 及受控回调按相同 C17 配置逐个编译；宿主驱动用 `rustc --edition=2021 -Dwarnings -Cpanic=abort -Copt-level=2 -Cstrip=debuginfo` 链入所得对象、解析器及宿主库。MFAC 组合另加 `--cfg os_ext4_first_slot`，改用 GCC 重编 C17 对象，另编 `src/user/first_account/lib.rs` 和宿主记录槽驱动。两套库的宿主和 UEFI 目标编译均通过。

```text
d49d043d500c2a24f46c4bbd30f0f99c1e830b441bb129e4e2b8870129a6bad9  output-host
a62840fd833372363bb84c9ac0b18ec10d94bba9b2196ffb1a2e78cd74d23c5a  output-uefi
1f706f1009ccc36964b5e9cf5a09792838b4cb5e9192eaf64ffb0bedc15fd94b  output-slot-host
938dc0c7bd5cec3ac6164fd5e74386d020bc37d1c2f16fa9e6b176d688e33875  output-slot-uefi
```

以相同 UEFI 编译配置改为 `--crate-type=lib --emit=obj`，不用明确的 crate 名、codegen-units 和离线开关。部署档另链接按 `--cfg mrd_system_manifest_v1` 编译的 installed_root。四个 ext4_probe 对象与父树经 `cmp` 逐字节一致：

```text
747c7aa950da4c4f492c7a3694ba31a8e1be9560ceaf59e9bff3fba3b48b8c50  ordinary
3a8db57875d2d23eef6c8da28172aa5310613bc222f17aa2f8b234bfdafb8977  os_installed_system
6908b6761004c5ff46f0316d432c9e52c4f3286cfd083c67e8aa6ca67e55e128  os_ext4_journal_check
a6a476198f41dca16f15fa4c2cc546c9b809040890497d604e106565781e0126  journal+dir+rsc+vfs_ext4_data
```

原有 ordered、HOME、两页恢复、MFAC 四档独立库仍可编译；未选新开关时，HOME、MFAC 两档导入 output 均按预期失败。单开 output、缺 HOME、以及同开部署、日志检查、资料 VFS、目录诊断、资源检查、两页恢复之一的八个组合均被编译守卫拒绝。

## 人工盘与主矩阵

每次新建私有 28 MiB 稀疏普通文件，唯一 GPT 分区从 LBA 2048 起，共 49152 个 512 字节扇区。只在文件内偏移 1 MiB 后的 24 MiB 范围读写。外层独占锁覆盖每次调用，提供者逐调用核对文件类型、设备号、inode、单链接、长度、GPT 分区 ID、起止扇区、文件系统 UUID、位置和视图、挂载、授权代次。写前及写后独立核对分区外字节 SHA-256，拒绝和放弃检查整盘 SHA-256 前后一致。所有工作盘均为本批新建，未使用现有系统镜像。

```sh
sfdisk -q --wipe never --wipe-partitions never --no-tell-kernel gpt.img
sfdisk -J gpt.img
E2FSPROGS_FAKE_TIME=1798050328 mke2fs -q -t ext4 -b 4096 -I 256 -N 256 \
  -O none,filetype,extent,64bit,extra_isize,metadata_csum,has_journal,ext_attr \
  -J size=4 -E lazy_itable_init=0,lazy_journal_init=0,root_owner=0:0 \
  -U 394328af-fb7b-4318-bab4-99dc502336e8 -d - before.ext4
e2fsck -fn before.ext4
debugfs -R 'logdump -a' committed.ext4
e2fsck -fn result.ext4
debugfs -R 'stat /home/testuser/c.txt' result.ext4
debugfs -R 'ea_get -f claim.bin /home/testuser trusted.meridian.home' result.ext4
debugfs -R 'cat /home/testuser/c.txt' result.ext4
```

A 预置根属主 0755 的 /home，B 从独立 HOME 卷的根目录开始，标准工具用 `/testuser/c.txt`。两者均用 `home::create` 建测试目录。对每笔成功事务捕捉第四次刷盘的已提交、未原位回写窗口，核对 JBD2 描述、序号、标签、转义和全部日志副本；此时目标原位仍为旧值，仅卷超级块已置恢复位。清洁后比对分区与独立快照、各块实际变化、空闲计数、序号、日志退役、分配、属主权限及所有已建文件内容。仅在独立进程中运行标准检查和 `home::lookup`。主矩阵共 32 次文件系统检查（含两份初始卷）、30 次 HOME 重开、100 次逐文件 `debugfs cat` 比对。

| 每种布局 | 次数 | 观察 |
| --- | ---: | --- |
| 文件缺失时新建 | 7 | 6 次覆盖模式，1 次追加模式；父子同表和分表均覆盖 |
| 既有文件追加 | 3 | 保留原前缀；含前台子进程和 4090 → 4096 字节 |
| 既有文件覆盖 | 4 | 原 inode、代次和数据块保持；含缩短补零、二进制、JBD2 魔数转义 |
| 拒绝或放弃 | 42 | 零写、零刷、逐笔整盘哈希不变 |

Shell 每次 READ 一字节，`msh_run_v1` 预算 11；输出经过 `stage`、分块 WRITE、`finish`。先后运行 `echo hello > c.txt`、`echo world >> c.txt`、`echo z > c.txt`，实读为 6、12、2 字节，文件版本 1、2、3。字面回显开关带重定向被拒，`echo -- off >> fresh` 输出正文。1201 字节的短写测试以每次最多 7 字节共 172 次完成。二进制和极限尺寸另经 Rust 流直接写，不声称这些字节由 echo 生成。

前台测试角色仅在宿主受控回调内用 `fork`、管道和 `waitpid` 产生实际子进程与退出结果。子进程关闭传入的测试盘描述符，只向管道写固定字节。退出 17 时，已暂存的输出被放弃，旧文件保持，缺失目标不创建；退出 0 且 CLOSE、WAIT 各暂停一次再继续时，仅在成功收尾后发布一次。进程调用适配不是来宾 SPAWN/WAIT 实现。

```text
layout=A seq=2 inode=14 generation=130 bytes=6 writes=29 flush=8 auth=3
layout=A seq=3 inode=14 generation=130 bytes=12 writes=17 flush=8 auth=3
layout=B seq=4 inode=13 generation=130 bytes=2 writes=17 flush=8 auth=3
msh code=17 problem=0 write-calls=3 stage=1 finish=1 child=1:17 close=0 publish_error=0
layout=B case=child seq=5 decision=Some(Ok(None)) reads=48 writes=0 flush=0 auth=1
layout=A case=stale-content seq=16 decision=Some(Err(Rejected(9))) reads=132 writes=0 flush=0 auth=2
```

拒绝项还包括错误或过长路径、未授权目标或操作、整块已满、先成功写一部分再超限、零字节与 257 字节单次写、失败后再写、空输出、丢弃、未收尾、启动和关闭失败、短写途中失败、无权限或撤权、UID/GID、HOME 身份及标识不符、视图或挂载及授权代次变化、会话变化、仍有其他写者、代次预留改变、旧时间、模拟读取错误和读回旧内容不一致。读回不一致仅在只读宿主回调注入，不改盘冒充正常现场。

## 独立竞争与隔离

另起新盘，在原输出暂存与发布间，由另一笔单独授权的真实事务先替换原目标或先创建同名文件。两种布局共 4 次原事务均拒绝，原事务自身零写刷，另进程读到的均为先提交者的 14 字节内容。是顺序交错，不是多核并发压力测试。

另起四份一次性盘，各仅执行一种失败测试。两种布局各一次首写回调拒绝（一次请求，没有实际写入），各一次第三道刷盘返回失败（六次写请求、前两道刷盘已确认，未请求提交记录）。均停在准确的 `Unconfirmed` 步骤，立即隔离并结束该副本，不再重试。不以此推断真实掉电或撕裂写行为。

```text
layout=A case=peer seq=3 decision=Some(Err(Rejected(9))) reads=107 writes=0 flush=0 auth=2
layout=A case=peer seq=4 decision=Some(Err(Rejected(9))) reads=107 writes=0 flush=0 auth=2
layout=A case=unconfirmed seq=3 decision=Some(Err(Unconfirmed(RecoveryFlag))) reads=140 writes=1 flush=0 auth=3
layout=B case=barrier seq=3 decision=Some(Err(Unconfirmed(Records))) reads=127 writes=6 flush=2 auth=3
```

## MFAC 与输出共存

组合档先在新样本经首次账户服务和记录槽驱动依次准备、建目录、发布锁定记录。A 单卷，B 两卷且整个测试操作同时独占两份文件；B 的独立 HOME 另用 UUID `a027c8e1-6daa-4153-8d79-cd1a419cee36`。再用**独立的宿主测试授权**检查共存，绝不从锁定账户推导登录资格。每种布局用 Shell 新建、追加、覆盖各一次，另查非零子退出、绝对记录路径与目录穿越各一次。每次另进程读槽，12 次均保持 Locked；B 的物理根盘整盘字节不变。

每次正常输出后重新比较 `/accounts` 及 `/accounts/account` 的完整 inode 记录、数据块、权限和 120 字节 MFAC 正文。HOME 的 inode、代次、属主、权限、链接、大小、映射和受保护内联属性原字节保持；新增目录项引起的正常父目录版本和时间变化不算属性损坏。每种布局的三次输出另过 `e2fsck -fn`、日志及全文比对。

```text
layout=A cmd=echo hello > c.txt size=6 inode=16 version=1 account_bytes=identical home_claim=identical
layout=A cmd=echo world >> c.txt size=12 inode=16 version=2 account_bytes=identical home_claim=identical
layout=B cmd=echo new > c.txt size=4 inode=13 version=3 account_bytes=identical home_claim=identical
9860d46773c842d3166df93557e6565b2e70cfb709b4e24f2126430f0f276e20  MFAC-A
0529ea75ef4dd2bb5687d6cc3a3ff26a7ba65e9de1cc1a6a23b888ec9f15a923  MFAC-B
```

## 证据摘要

初轮在 241ef34 上单独编译、链接和冒烟。第一版驱动在首写回调拒绝且文件句柄只读后仍复用该测试盘做下一个失败用例，不满足逐份隔离的测试要求，该轮不作隔离证据。随后改为每种失败另建一份工作盘；增加无正文的 Resume 复核、交错提交，全部重跑。叠入 7d3bdef 后复用同一地址核对并增加禁混编守卫，再按上文精确候选树复测。没有把预期编译拒绝、运行拒绝或注入故障视作正常提交。

以下仅留原始日志 SHA-256。compile、link、quick、newbase、proof、replay 均按预期；matrix01 为上述开发轮，matrix02 为父树更新前复测，matrix03、combo-build、combo01 为最终主矩阵及组合档。无全量日志、临时盘、二进制或压缩包入仓。

```text
2f1bd11d3961b3246418f287be3d484a385d5c66155fa66827fa063d91194d4c  combo-build.log
c16a4e2b00d28898a3a502452ed5406a2312e3c767edfd164b0cd28672defc7f  combo01.log
b0c898f3bfe827dac5788cdcf8303d988121eb3643d76d1ef87fe28b1133cf24  compile01.log
825f1baff3a622658fc12070c8e994404e2621814af260f6d993d5994717c21b  compile02.log
d712e94f7180889e294c27d5dab7d775699c6fd932760d99b9f9856f4ed4b342  compile03.log
b94980735fe4ccf6da11f823eb3dc99390b7e6b0a388b067bc57b44766946e33  link01.log
edba64c6c5e21a157ba84f70a74c576395c4bdb80a53215ac9d56f7d221c173f  link02.log
fdd04a5a7716a1d4fc3160e4236a2b00aa0c2d17d2646b6457cb85cb8cbc7bab  matrix01.log
e5fb3a49ddf6627905c6a7290e0b0f916cc8e21eea4afa41965601c93a8e386b  matrix02.log
ab4cb4e0aa02b62ffaedc41925ad285eda20ed0343a75f409107c88b06e7565f  matrix03.log
028aac98aded3b22da6071dc112350907eccd762e387db666a00b83de821628f  newbase.log
1998d0d9f5b8de1206786b6544c874b2f1ca83d68dbd495c446594f47bd09078  proof.log
4a46b452a7c6b9bdf0ec8d32a2fe51584e299f2e7425e9c1743f13b8b5a3d8db  quick01.log
5701ad73bc0a87d4605afe1f9454395bb13c4212d8df7c8cd9b1bdf920b45cca  replay.log
```

## 主代理复验与最终整合范围

在独立检出复现原候选 `48dc02efc233139d7eebcaca23ab022662778367`，以精确六文件变更核对后，另对最终树 `b8f1c6e195999e8dc67b1de300c641ed56ea237f` 重新编译、用另外新建的提交流程跑 A/B。两轮均通过真实 Shell 解析执行与定长事务接口：新建、追加、覆盖各一次，三个未授权路径或无效退出拒绝；已发布账户始终锁定，账户字节和 HOME 受保护标识不变，B 的独立根卷逐字节未变。另独立复跑原版 A/B 的短链（真实 `>`、`>>`、缩短覆盖，子进程 17 不写、成功子进程经延后一次收取仍只提交一次）。未接真实普通会话、未执行来宾或写实际设备。

| 独立记录 | SHA-256 |
| --- | --- |
| 原候选两库及 Clang Shell 宿主编译 | `da550ed15e82993961275117c8eefb19a6b5d703cdbeccda7670acfd365ba58d` |
| 原候选 A/B Shell 短链 | `4a46b452a7c6b9bdf0ec8d32a2fe51584e299f2e7425e9c1743f13b8b5a3d8db` |
| 最终整合文件复核 | `88ad4f4d4f0ca12b8d7dd190feb15ff86e21ff94c06232ac7c3119ad3dbccef4` |
| 最终整合双目标及宿主链接 | `8f566ffa7bcc1427db2881b1c5bda079d4e082e16b6153a20713d1ab6b6bec51` |
| 原与最终 A/B 组合事务（日志恰相同，实际重复使用新文件） | `c16a4e2b00d28898a3a502452ed5406a2312e3c767edfd164b0cd28672defc7f` |
