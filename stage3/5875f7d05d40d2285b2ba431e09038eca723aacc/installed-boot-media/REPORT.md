# 3A-3 · D-029 部署交接测试光盘：宿主封装与双固件启动

2026-12-26 UTC，主仓 `5875f7d05d40d2285b2ba431e09038eca723aacc`，源码树 `45cd66c9bd27a3d054f98f4f973a110c2f876a45`，对照 `aa4cb80f59135ec95d2bb4f0eeb16972c3b3bae2`。本记录只对应宿主构建和普通文件检查，**不含固件运行**。未启动 QEMU、接入设备、挂载或写入磁盘、运行安装器或执行 PE，无来宾串口或截图。本项不能证明已切换根卷、校验清单正文、启动系统服务或完成 S3-BOOT。

## 构建与隔离

独立 Linux x86-64 容器，普通用户，UTC，umask 077。Clang/LLD 19.1.7、GCC 14.2.0、Rust 1.85.1、GNU Make 4.4.1、coreutils 9.7、Python 3.13.5、NASM 2.16.03、dosfstools 4.2、mtools 4.0.48、xorriso 1.5.6。Make 用原清单核对工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，调用其中的 `scripts/bios_image.py layout`，未换工具或调整容量。

干净工作树，候选先执行常规目标，再单独生成部署模板；另一份接收检出仅准备固定工具缓存和经审定的输入，不构建内核。对照树将部署模板和常规目标放在同一条 Make 命令。候选补丁在第二份干净检出应用后，Git 树相同，`git diff --cached --check` 通过。修改的两份文档代码块闭合，新增或改写行的 12 个本地链接和锚点通过。

```sh
umask 077
make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb
test ! -e build/installed-root
make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-base installed-root-tool
```

两棵构建树各通过 5 个宿主程序和 23 个 Python 用例（含模拟的加速器选择，不是启动实测）。常规目标未生成部署目录。普通 EFI、普通 PDB、Live EFI、Live PDB、BIOS 裸镜像、Live ISO、USB、early.img、部署模板和部署 PDB 共 10 件逐一 `cmp` 相同。普通 EFI 476,672 B，Live EFI 1,019,392 B，距 BIOS 限制余 12,288 B；部署模板 484,352 B。

```text
4cf55c7171ecfede640feee422e9e9b58d7dc196b2c8e1202755d9edbe089408  build/esp/EFI/BOOT/BOOTX64.EFI
12478979a2044db6652fce1a2ce5fefa57690f6f0f12d603273f41eae384adcb  build/live/BOOTX64.EFI
84bcc6ec219a9d18ba1687212b85d3c364c154e59da10490550dfd30d575d7cb  build/MeridianOS-x86_64.iso
a9fb9b0c42bd937eb2b760f446b9f9f7e4d333b41d57b25cd479e73de42e46a3  build/MeridianOS-x86_64-usb.img
```

## 封装输入和重现步骤

两次分别取自对照、候选的 `kernel.base` 和 `early.img`，另备 42 B 的 `system.manifest`，内容为 ASCII `MeridianOS D-029 opaque transport fixture` 加 LF。它只是测试运输完整性的字节串，不是可用系统清单。A 使用以下独立计划，B 只把末行换成 `home B 5d237edf-1234-4567-b90a-111011121314 12131415-1617-4819-a021-222324252627`。均以 LF 结尾。

```text
MRDROOT 1 dev
kernel 484352 883064c3e82db24d58aebda15bd877bd83c28b2accef218e584e1d28a59d4fd5
early 4112 0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32
manifest 42 6ebb892c182b91ebe8f5a6f6fe8f70d38905bcf87580751dc905f7bfa829187d
root 12345678-9abc-4def-8102-030405060708 90abcdef-8123-4567-89ab-cdef01020304
home A
```

宿主先在模板中定位唯一 `.mrdroot` 零槽，按 D-029 布局将模板前段、预分配标识和已审定输入构成的 256 B 记录、模板剩余部分依次送入 SHA-256，**不从接收件反推凭据**。每份凭据都为 484,352 B，摘要见下。然后用正常工具在独占工作目录分别 `pack`、`check`、`seal` 和 `verify`。让测试接收方各自只复制这三份单链接普通文件。

```sh
# 生产方在独占工作目录执行，tool、plan 使用绝对路径
"$tool" pack < "$plan"
"$tool" check < "$plan"
"$tool" seal < "$plan"
"$tool" verify 484352 "$approved_sha" < "$plan"
# 接收方在源码根目录，先以独立的空目录准备当前布局
in=build/installed-root/received
mkdir -m 0700 -p "$in"
cp -p "$sender/kernel.sealed" "$sender/early.img" "$sender/system.manifest" "$in/"
MRD_SEALED_BYTES=484352 MRD_SEALED_SHA256="$approved_sha" \
  make --no-print-directory -j1 REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-iso < "$plan"
```

只生成 `build/installed-root/deployment-<封装PE摘要>.iso`；更换布局前移走整个接收目录，不复用输入或替换旧输出。两棵候选树的同布局光盘逐字节一致。

```text
A sealed 484352 5d01f3c478556a57f9a02c9e80836ae4147ad4b2faf22443d8e93384716c0b3f
B sealed 484352 44eea5d61dc78f24bc417476d656725a368a3b2ab39f1d455b35de0ddb402d7b
A ISO  17657856 5f5e0366abab3c35b6329caff4b8f4a7216c8ec00d9b904f68dd38aaaf9b3bbe
B ISO  17657856 a611bb5890f496be2a14b70b5d3e0554ac00e44cf88a1df812aca1664470c623
El Torito boot img :   1  BIOS  y   none  0x0000  0x00      4          34
El Torito boot img :   2  UEFI  y   none  0x0000  0x00  32768         280
```

## 成品核对和失败记录

- 目标按光盘目录读回物理区间；Legacy 核对引导信息表内自身 LBA 及表外全部字节，UEFI 比较整份 FAT16 并用 mtools 取出 EFI 文件与同一已核对 PE 逐字节比较。
- 独立执行 `python3 -B inspect_image.py 计划目录 源码根`，不经 xorriso 或 mtools。解析 ISO9660 与 El Torito 原始目录（LBA 33），校验目录和 Legacy 信息表校验和、系统区全零、卷标 MRD_DEPLOY、两项无仿真。两份均为 0444、单链接。Legacy 从 LBA 34 起占 246 块，第 43 块开始为 PE，尾块补零。UEFI 从 LBA 280 起 8,192 块，双 FAT 相同，独立遍历 EFI/BOOT/BOOTX64.EFI 链。两个入口的原始 PE 皆与交付件相同且整张光盘中恰有两份；`.mrdroot` 位置 0x75800 长 256，`.early` 位置 0x74600 长 4,112，分别等于本布局记录、早期镜像。还原零槽后与模板相同，未发现另行写入的计划或清单正文。
- `python3 -B contracts.py 计划目录 源码根` 首轮检查的预期报错文本不准确：指定其他 BUILD 且开启可复现构建时，已有全局检查先拒绝（`REPRODUCIBLE=1 requires BUILD=build`），不是新目标先拒绝。只修正检查预期，并增加关闭可复现构建的独立覆盖，未改产品。
- 复测通过 13 项预期拒绝：缺接收目录、缺凭据、命令行取代环境凭据、混合目标、两种配置下非默认 BUILD、缺早期镜像、缺清单、非私有目录、凭据长度不符、使用另一合法布局的凭据或计划、输出已存在。另测 `make -n`，无写入。输入及已发布文件的 inode、mode、修改时间和摘要均未变化，未残留临时目录。
- 之前对 `08abb93f3be679756e6a1d7c2104b75ad7ff7764` 的同类试构建、A/B 封装和两次回读均通过。上游新增 Lease 后部署模板摘要变化，已在新基线重建并另行核对以上全部凭据；旧光盘不是本次验收样本。

## 全量宿主日志 SHA-256

前一轮为旧基线及其候选，第二轮为保留 Lease 的对照、最终候选和独立接收端。仅 `contracts-first.log` 记录上文所述检查预期失败，其他构建与检查结果如上。日志含临时路径，按规则不上传原文或镜像。

```text
7f7e0c3289f8a1f51782af31c171568cfb848e87297305300f65da471104539a  base.log
1ebf597d5f4c12e1d45917b8f3643baeedc50f6c9634f835a36466d9e76254bf  candidate-build.log
c523a46b5c88e1f563ee1736b9f2c5326b45905e39a98c8ab529b2c8cf7011dd  candidate-optin.log
bb75f51d71a64ca388b65d50e00d9b4d873abd34dc08f7efa5a44f225199ddbf  prepare.log
2ec6e02b9f4897f9538a1f5c9723c3d494343fd312c44384f4aca31b8359078d  media-A.log
b6c245d38aede8d566e279e66b56090e66cd36801c583fff1f8bbb2459ee657c  media-B.log
2d69b3fad01bc5a7a7691aa490bcd694cb8655de0659ff41c836d8ef7bc1c75f  repeated-A.log
fd195f15890081228f561963c620adb913d4dc1f6f0882aa84cf41092f3f36e4  repeated-B.log
f407f10dbb2776982daca42215bc7a2c4a8ef4510954d44f4ff74255d88960b8  inspect-receiver.log
f407f10dbb2776982daca42215bc7a2c4a8ef4510954d44f4ff74255d88960b8  inspect-repeat.log
6e0ca1a6fc05ae2cbad2bdcae3865d494776f6bf51a854e45e4677c9cb1c0837  latest-base.log
41f6008e38259b2730882270123bacc93d9a9626d70557e60fc5ccf51da44af2  latest-build.log
50ba42c84016d20d1e0b74e682951cd4a5fb8ca6d48639db187c7a44b7d6be5d  latest-optin.log
f91d31d29c7fd906aba3838d8faa8d81492709a4c479a363a460700c154da0b0  production/contracts-first.log
6790afec405ca01202ad5303ff101a53202baad71f52bb700db55709da359c3b  production/contracts.log
913be06cb3691283ba41241115cabae9886844bcca41872d5a686b50b6e8a0b2  production/documentation.log
7c7102b498c1913ed856c771a3dbd656af31afb04a3a11549a05f93f392a01bb  production/environment.log
f31d3242dd8bac46ddd727d66a835ba54dede9541de7759304be136844132cd9  production/inspect-receiver.log
986926d5ef0b47025b8b930eb41cc55f843727017d11606d8fb9d240425388d6  production/isolation.log
eb929a524f6f8697de3abfddb59aae6679417242c16c34aa18e869a8cb311457  production/media-A.log
ba7c3e0a2bf2104b62e47bf4cc43e836fe935abfbb4eac5f42a228923fe7f956  production/media-B.log
54f00dc645bdb9a174adbae8a8cd214865c76cdc017843e63d7c1365957d197f  production/review.log
d9554e797b731cd0f9dd9add70f91a8db895fcef1612bd451221593ae3b083f0  production/seal.log
f31d3242dd8bac46ddd727d66a835ba54dede9541de7759304be136844132cd9  duplicate/inspect.log
ee5986fdd6cb9726e303c281aae487673eaf07f1f9b5bfe6000e20957cedeab5  duplicate/media-A.log
a54bd926eeed714d012d1be5f3d4bc5439b65b51a57fce86b34792f43bc77e0b  duplicate/media-B.log
54f00dc645bdb9a174adbae8a8cd214865c76cdc017843e63d7c1365957d197f  duplicate/review.log
d9554e797b731cd0f9dd9add70f91a8db895fcef1612bd451221593ae3b083f0  duplicate/seal.log
```

## 整合：部署专用 ISO 真正进入双固件来宾

精确树 45cd66c9bd27a3d054f98f4f973a110c2f876a45；2026-12-26 UTC，独占 QEMU q35 TCG、单核 256 MiB、无网络、无硬盘。SeaBIOS 和 OVMF 分别读取 A/B 两张只读 ISO，逐台运行；OVMF 用一次性变量副本。不是用维护 Live 冒充。
四次都输出对应固件的交接成功、已读记录与正确 HOME A/B，以及 root not bound; stopped；未出现维护 TTY。预期停机后由 QMP quit 退出，不把 QMP quit 记成来宾关机。未访问根卷、运行用户程序或启动服务。
启动前有一次本地 Python 夹具括号错误、一次预检的 OVMF 摘要抄录漏字；均未启动来宾。修正夹具语法和预期摘要（复用固定工具版本）后通过预检。镜像和固件文件未改动。
全量 QEMU 编排日志 SHA256：8233ba43c4e46dacf04fae014841e229fb6d53d97f2683eac4df6426609a5933

### HOME A / bios

窗口 2026-12-26T12:37:55.412112+00:00 → 2026-12-26T12:37:56.585101+00:00；ISO SHA256 5f5e0366abab3c35b6329caff4b8f4a7216c8ec00d9b904f68dd38aaaf9b3bbe；PNG SHA256 1e1395c06aba75dc8b4f659b81769b0cf691990641a558ae391483d59e801a21（不公开）。
光驱统计：{'rd_bytes': 512000, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}。
- serial.log SHA256: 6f2b220600f83ec296f2f415ca7fdf068d452bc087861813168a02da9a85a823
- kernel.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
- qmp.log SHA256: 7cb893704362a4e2809d5c13a45cade3a1eb6e540a76de9b1dd4c2a6acd400aa
- stderr.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

```text
BIOS: long mode handoff complete
MM: kernel PE split WP=1 NX=1
INSTALLED: record read; HOME A
INSTALLED: root not bound; stopped
```

### HOME A / uefi

窗口 2026-12-26T12:37:56.588061+00:00 → 2026-12-26T12:38:04.197350+00:00；ISO SHA256 5f5e0366abab3c35b6329caff4b8f4a7216c8ec00d9b904f68dd38aaaf9b3bbe；PNG SHA256 bc61fee313067e90d6eb861b1793931ef190381d1afcf41ded30f808d7ed805e（不公开）。
光驱统计：{'rd_bytes': 641024, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}。
- serial.log SHA256: 5ba4db51b37b901c1f60c40180c45f245cbbad09ed964b861888d42ea2773b52
- kernel.log SHA256: b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a
- qmp.log SHA256: 9935742126fdf4b23ae991cfb0ebe5beaf3372067137068a805c39c8ac138a70
- stderr.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

```text
UEFI: ExitBootServices complete
MM: kernel PE split WP=1 NX=1
INSTALLED: record read; HOME A
INSTALLED: root not bound; stopped
```

### HOME B / bios

窗口 2026-12-26T12:38:04.198551+00:00 → 2026-12-26T12:38:05.327005+00:00；ISO SHA256 a611bb5890f496be2a14b70b5d3e0554ac00e44cf88a1df812aca1664470c623；PNG SHA256 ef43b3c56c154541fe17109753ef356aff6c7024c73870be03eaafbc60b10836（不公开）。
光驱统计：{'rd_bytes': 512000, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}。
- serial.log SHA256: d187b5cd4da6c143da6141fcb1c8a86333b3a5570623dd73bcd5838086edbf50
- kernel.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
- qmp.log SHA256: 8be46e3d123cb686c56780f218f2f5b3647d71bd2409d418c538430e92af78c7
- stderr.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

```text
BIOS: long mode handoff complete
MM: kernel PE split WP=1 NX=1
INSTALLED: record read; HOME B
INSTALLED: root not bound; stopped
```

### HOME B / uefi

窗口 2026-12-26T12:38:05.327826+00:00 → 2026-12-26T12:38:10.863596+00:00；ISO SHA256 a611bb5890f496be2a14b70b5d3e0554ac00e44cf88a1df812aca1664470c623；PNG SHA256 d71c2b945d705452f2419b7f4282e193516c45b1870a08ca10b47fe78975637c（不公开）。
光驱统计：{'rd_bytes': 641024, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}。
- serial.log SHA256: 23c6f25b6008bafeb731cddf8f3373994ecf15e26a5781dfd938f9ec8e5e1203
- kernel.log SHA256: b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a
- qmp.log SHA256: 66e24de413101cba91531edecf6c9ff9e319f329ca4f5da40b1c2f7dd5f95c71
- stderr.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

```text
UEFI: ExitBootServices complete
MM: kernel PE split WP=1 NX=1
INSTALLED: record read; HOME B
INSTALLED: root not bound; stopped
```
