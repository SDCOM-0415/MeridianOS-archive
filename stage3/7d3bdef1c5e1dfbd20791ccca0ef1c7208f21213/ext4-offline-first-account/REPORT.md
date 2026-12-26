# 首次账户：离线 ext4 根卷 MFAC 记录准备、读取与同卷发布

2026-12-26（UTC）；主仓 `7d3bdef1c5e1dfbd20791ccca0ef1c7208f21213`。以下为在父提交 `241ef342769d221a29170e1933dab9cac4572ad1`、父树 `4f6e434ce66a7992725b19aa20d92ebf24e915e7` 上对候选树 `9a2b64cf11ec439bf88c51307f3281716ac0583a` 的独立宿主验收。

**通过的范围：** 真实 `first_account::Service` 通过外部宿主适配器完成 8 组试验：各在新建普通文件盘上写入根卷待提交记录、创建 HOME、在根卷内发布原记录。全程 24 笔 JBD2 事务、630 次 4 KiB 写、192 次刷盘、49 次 `e2fsck -fn`、468 次预检拒绝且零写。最终状态都是 `Locked`，不授予登录权限。

**不含：** 生产 `Filesystem` 桥接、真实挂载或设备授权、跨重启不复用创建标识分配、凭据校验、可交互登录、脏日志回放、断电恢复及跨卷原子性。未接入 Live、安装器或默认启动；未启动 QEMU、未执行完整镜像构建或双固件验收，没有来宾画面或截图。此为子项证据，不是阶段验收。

## 环境与构建

Linux x86-64 本地容器，rustc 1.85.1、Python 3.13.5、e2fsprogs 1.47.2、sfdisk 2.41.5；无加速、无真盘、无挂载。补丁在临时索引内以 `git read-tree`、`git apply --cached --check`、`git apply --cached`、`git diff --cached --check`、`git write-tree` 重放，与候选树一致，7 个文件 SHA-256 核对通过。

```sh
flags=(--edition=2021 --crate-type=rlib -Dwarnings -Cpanic=abort -Copt-level=2
       -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1)
rustc "${flags[@]}" --crate-name=meridian_slot --cfg os_ext4_ordered \
  --cfg os_ext4_home_create --cfg os_ext4_first_slot src/kernel/ext4_probe.rs -o libmeridian_slot_host.rlib
rustc "${flags[@]}" --crate-name=first_account src/user/first_account/lib.rs -o libfirst_account_host.rlib
# 对两库另加 --target=x86_64-unknown-uefi，分别编译为目标 rlib。
rustc --edition=2021 -Cpanic=abort -Copt-level=2 -Cstrip=symbols -Dwarnings \
  --extern meridian_slot=libmeridian_slot_host.rlib --extern first_account=libfirst_account_host.rlib host.rs -o host
python3 -u check.py ./host A/normal A/steps A5/normal A5/steps B/normal B/steps B5/normal B5/steps
python3 -u outside.py ./host
```

`host.rs`、`check.py`、`outside.py` 是此次外部临时驱动，不属于主仓。按 Makefile 的 rustc 目标参数直接编译 ext4 对象，以 `cmp` 比较默认、`os_installed_system`、`os_ext4_journal_check`、联合资料 / 资源 / 日志 / 目录诊断四档，均与改动前逐字节相同。原独立 ordered、HOME、旧替换恢复库仍能编译；原 HOME 不导出记录槽。新开关单开、缺 HOME、与已安装系统、Live 日志、资料、目录、资源、旧恢复分别混编共 8 项按预期拒绝。

## 样本与方法

- 私有临时目录每卷新建 28 MiB 稀疏普通文件，GPT 唯一分区从 LBA 2048 起长 49152 个 512 字节扇区。A 为 ROOT 一盘；B 为 ROOT、HOME 两个独立盘。以 `sfdisk -q --wipe never --wipe-partitions never --no-tell-kernel` 在新建文件上制表，`sfdisk -J`、`dumpe2fs -h` 和原始元数据读回核验预定标识及边界。试验以外不写盘，未使用系统设备、既有镜像或真实账户资料。
- 仅在新建 24 MiB 文件执行 `mke2fs -q -t ext4 -b 4096 -I 256 -N 256 -O none,filetype,extent,64bit,extra_isize,metadata_csum,has_journal,ext_attr -J size=4 -E lazy_itable_init=0,lazy_journal_init=0,root_owner=0:0 -U <预定 UUID> -d - <新建文件>`，将其装入新 GPT 分区。根卷预置 0:0 的 `/accounts` 0700、`/home` 0755；带 5 后缀时用 512 个 inode 和五个已有根属主普通文件，使父子 inode 分处两张表块，并使用 23 字节账户名。其他样本使用 8 字节名称和共表布局。
- 外层在每次宿主进程运行期间对全部样本持独占锁，核对 GPT 及分区外 SHA-256。内层按每次访问核对文件类型、设备号、inode、单链接、长度、分区边界与整份绑定；外部提供者用预定的合成名称、非零创建标识、代次、部署标识和请求核准正常操作。每次写前均经过两次授权。区分宿主提供者的受控契约与真实系统的授权。
- `normal` 从空槽一次调用 `Service::create`；`steps` 分别在准备、创建目录、发布的**完整清洁提交后**，由外层适配器模拟丢失成功回执。每次换进程和有效代次重开；前两次只见 Pending，经显式 `Service::recover` 只补未做步骤，末次见 Locked，不重复写。另进程重新检查已发布状态并拒绝重复创建。
- 每笔事务在第 4 道屏障保存本轮临时观察副本，`debugfs -R 'logdump -a'` 确认描述块、顺序、目标与提交块。按独立推导的目标逐页核对：提交后、原位回写前，除恢复位及相应校验和外目标仍为旧页；日志映像与最终页对应，清洁后全分区 6144 页只有预期目标及日志头不同。用 `debugfs -R` 的 `stat`、`cat`、`ls -p`、`ea_get` 读回名称、权限、内容和 HOME 受保护创建标识。全部清洁结果用 `e2fsck -fn` 检查，不执行修复。

## 结果

每行各跑一次 normal 和 steps。拒绝数为各路独立预检调用数，非去重的缺陷或用例类型数。分区外内容、保留文件及 B 被遮盖的 `/home` 均不变；B 的目录创建只写 HOME，准备和发布只写 ROOT。

| 布局 | 每路写 / 刷盘 | normal / steps 拒绝 | 根记录 inode / 数据块（前后相同） | 120 字节记录准备与发布 SHA-256 |
| --- | --- | --- | --- | --- |
| A | 75 / 24 | 39 / 67 | 14 / 1051 | `9860d46773c842d3166df93557e6565b2e70cfb709b4e24f2126430f0f276e20` |
| A5 | 84 / 24 | 39 / 67 | 19 / 1072 | `914181edb89f11678db1cb3457c5d178d50a1b1d28e4d937b987fb9eb498be69` |
| B | 75 / 24 | 43 / 75 | 14 / 1051 | `0529ea75ef4dd2bb5687d6cc3a3ff26a7ba65e9de1cc1a6a23b888ec9f15a923` |
| B5 | 81 / 24 | 43 / 75 | 19 / 1072 | `fdbac7138230490c3a4b2c45c2c2e22271275f1bdef9aee98b679fcd3980ac91` |

逐字节比对外部预期、待提交和已发布三份记录，0:0、0600、单链接；发布不重新分配文件，不改目录属主、模式。用户目录 1000:1000、0700，`trusted.meridian.home` 与原记录相符。发布的日志目标只有超级块、父目录表块和目录块，分表时再含子表块。以下为关键日志：

```text
JBD2 role=root step=publish seq=3 targets=[0, 4, 1049] before_checkpoint_unchanged=YES exact_after=YES
JBD2 role=root step=prepare seq=1 targets=[0, 1, 2, 3, 4, 1065, 1072, 5] before_checkpoint_unchanged=YES exact_after=YES
JBD2 role=home step=create seq=1 targets=[0, 1, 2, 3, 4, 36, 1065] before_checkpoint_unchanged=YES exact_after=YES
JBD2 role=root step=publish seq=2 targets=[0, 4, 1065, 5] before_checkpoint_unchanged=YES exact_after=YES
PASS layout=B5 mode=status stop=locked prior=locked view=88 calls=6 reads=[210, 264] writes=0 flushes=0 negative=0
PASS outside=both rejected=2 writes=0 flushes=0
PASS first_refusal Unconfirmed(RecoveryFlag), calls=1 writes_to_file=0 flushes=0 no-retry
PASS service cases=8 host invocations=48 journal=24 writes=630 barriers=192 rejected=448+20 clean=36+13 first_refusal=1
```

448 次矩阵拒绝含授权缺失或撤销、旧绑定、首次读取失败、无效请求记录、重复准备、HOME 尚未创建、记录或 HOME 身份不合、重复发布等。另在 10 组普通文件盘环境下各验证读取、准备均拒绝：目录权限不符、缺目录、已有其他条目、短文件、两个名称并存、目录锚点或代次不符、ROOT 或 HOME 的预期文件系统 UUID 不符、B 被遮盖目录非空。只读与负例整盘 SHA-256 不变。另 1 次由提供者拒绝第一笔写回调，未向文件发写，库仍保守返回 `Unconfirmed(RecoveryFlag)`，停用且不重试；不代表测试了写后掉电。

## 失败与复测

早期候选在 A 的目录已创建、尚未发布时，发布模拟预检重复使用同一目录枚举数组，误把已发布的新名称判作重复 inode。首次运行及诊断复现均在第二次授权前停住，未发出发布写请求；关键日志 `reject reason=Err(Rejected(2)) reads=[89, 0]`、`left: 1 right: 2`。改用全新的查找缓冲后先在 A 共表、B 分表各复测通过，再补充发布时间和原数据块复核，按上表复验最终候选。早期运行不计入最终统计。

全量日志只记 SHA-256 和结论：

```text
4db9c86208e7334061130b952cb7497e35afbacfe6ddf157707ad7358344e5d1  初版双目标库 PASS
3c1eb30c29514aafd4874b202b1291c44bb39e179e495cc3b459c462caddd55a  初版宿主驱动编译 PASS
b7e36a3e23aa6734052cb8a20609713647471fe3dbe6aea1aa6f80e63aee9154  初版 A 预检 FAIL
a07207e34cbb0f6b00f5515e0e9b7c09f75bf28b61414028ef36c61ba89d1770  诊断复现 FAIL
e821bdc6e8bae46138b1d7c4acefedc9f47288d7c6442029ea3013dac1623601  A 与 B5 分步复测 PASS
8a9e4de04ae68922740c616cd354eef5a1b5b7c6fab21b945ad7a2d3bc6c6fa0  最终库、四对象和隔离守卫 PASS
e82dac4da3a0609723d3e67daba6bb15b8c612dfb7b2ba1b07e34d508bdb5abe  最终矩阵及只读负例 PASS
d9e8e5ddbc6e5325dd9519773851cda2b0e311f306829b288e45800f77ff0028  临时索引重放与统计复核 PASS
```

## 主代理独立复验

从干净检出按前序确切补丁构成父树，并重放此补丁到主仓正式同一树。核对七个改动文件摘要后，另行编译宿主和 UEFI 两个目标库、链接独立宿主驱动，在另外生成的人工普通文件盘按实际 Service 路径复跑 A 与 B5 的正常提交点重开。独立完成 6 笔实际日志事务、22 次只读文件系统检查、两路状态共 142 个预检拒绝，加外侧对照 20 个无写拒绝；另测首写回调拒绝后零发写且不盲重试。实际检查不依赖原测试磁盘，未运行来宾、未处理实际账户或执行中断日志回放。

- 复验源码摘要日志 SHA-256：`420e93b61f5ea327e36005cbe3b0ebeb3a061a89a20bb45fde978627f4fb8d6e`。
- 主代理完整宿主复验日志 SHA-256：`c04449a84b9cae67697008fb35213da72ab57cb0161076c39e5a2df000fcded2`。
