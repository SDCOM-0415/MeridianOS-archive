# D-029 已选卷系统清单只读核对（宿主与产品对照）

2026-12-26 UTC。主仓提交：`93a6ad70c7aa9c0e774bafece0750f08646b8216`。原版 `b4fde99a9c2d7f09bc423da92e91214c595ba621`，候选 Git tree `068a680bd0af10762bcaff54878e51b651e35385`。下文 clean 是**候选**，rebase 是**原版**。

**范围**：仅部署内核、传统 Virtio 只读访问。完整外部部署记录、固定 8 目录、清单与 8 文件；捕获期间按卷和块复用首次读取，至多 173 × 4 KiB，按文件复用 64 KiB 工作区；复读比对并在所选卷身份、代次及模块引用约束内复核。核对内容不等于授权执行。未挂载 / 或 HOME、未切换 VFS、未启动服务、未执行样例或原生程序、未给出跨时间原子快照保证。此处只有宿主记录，来宾结果单列。

## 构建与范围对照

Linux x86-64，Rust 1.85.1，Clang/LLD 19.1.7，GCC 14.2.0，Python 3.13.5，e2fsprogs 1.47.2，sfdisk 2.41.5，GNU Make 4.4.1。构建工具固定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。独立干净目录执行：

```sh
make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-base installed-root-tool root-layout
make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb
```

- 原版、候选两组均通过，包括各 23 项 Python 测试和宿主原生检查；两组 early.img（4112 B）、root-layout.tsv、MERIDIAN.RSC（38130 B）逐字节相同。部署 kernel.base 原版 484864 B（`51f9515f1697d94d1a01b4978546049c6ad8e8b06fcc4b711f07bbf3c1340c8d`），候选 497152 B（`94f4287278cd27d73c3fac14e816beb5c25763804fbbaf6728a4047864cc6e22`）。
- 另两次干净部署构建（仅第一行）通过：`EXT4_PROBE=0` 454656 B，`VFS_EXT4_DATA=1` 499200 B，不算来宾用例。`git diff --cached --check`、53 个文档本地链接/锚点及代码围栏检查通过。
- **严格整件 SHA-256 同一性对照不通过**：两个普通 PE、普通 ISO 和 USB 的哈希均不同，不声明介质逐字节一致。对两个 PE 的全部差异逐字节断言，`.text/.data/.early/.reloc` 分别完全相同。普通 PE 均 476160 B，仅偏移 446812 的 8 字节 CodeView RSDS 标识不同。Live PE 均 1018368 B，余 13312 B，仅偏移 908496 的 8 字节内嵌普通 PE 标识、988532 的 4 字节内嵌普通 PE cksum（原版 44603729，候选 257616861）、988584 的 8 字节 Live 标识不同；内嵌 PE 起点 461684，与各自完整 PE 及独立 cksum 逐项吻合。未用普通维护来宾回归代替部署验证。

## 两套新建普通文件样本

1. 每组单独 0700 临时目录。按 MRDSYS v1 的固定路径、顺序与模式，以 Python struct 和 hashlib 独立拼出清单并与工具输出逐字节比对。默认配置、许可证、资源用项目实际产物。shell/device/init/login/mount 五个程序位仅用 `Meridian OS: inert <role> text only, not a program.\n` 重复后截断，A 长度 97/4096/8193/16385/65536，B 长度 4095/4097/8192/12288/65535。它们不是可执行服务。`mrd-installed-root manifest / pack / check-system / seal / verify-system` 均通过，另用原版 verify-system 验两套新包通过。
2. 新建 64 MiB 普通 GPT 文件，ROOT 从扇区 2048 开始，A 同卷 HOME，B 独立 HOME 从扇区 20480 开始，每分区 16384 扇区。8 MiB 文件系统用 `mke2fs -q -t ext4 -b 4096 -I 256 -N 256 -O none,filetype,extent,64bit,extra_isize,metadata_csum -E lazy_itable_init=0,root_owner=0:0 -U UUID`；ROOT 用 `-d -` 内存流传入 0:0 的普通文件/目录。`e2fsck -fn` 与 `sfdisk --verify` 均通过。不挂载、不访问真实块设备。
3. 宿主只读适配器以 O_RDONLY、O_NOFOLLOW 打开普通文件，替代硬件传输/枚举、调度上下文和映射的 PE 环境；实际项目的 GPT、ext4、模块注册表、部署读件器、C 桥接和既有 SHA-256 参与核对。GCC + UBSan（C 部分）与 Clang 分别跑 A/B，以下每行各得到两次：

```text
PASS HOME A root=1 home=0 manifest=1680 files=8 GPT_scans=16 inventories=4 visits=4 ext4_page_reads=131 capture_blocks=55 writes=0
PASS HOME B root=1 home=2 manifest=1680 files=8 GPT_scans=25 inventories=4 visits=7 ext4_page_reads=156 capture_blocks=54 writes=0
```

4. 新建独占 received，按独立 seal 长度和摘要提供 MRD_SEALED_BYTES、MRD_SEALED_SHA256，执行 `make --no-print-directory -j1 REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-iso < root.plan`。两套 ISO 的 BIOS/UEFI 目录读回位置为 LBA 34 / 286；前后输入校验一致。

## 核对摘要（SHA-256）

```text
HOME A
72f302721b83884577b38da2dd72bf755d7453e155d9ed0866797e079946c87f  medium.img
3493e6754753cc5fe4d152426991780632d6c2028c5a13e7db5b5797d653e2d0  deployment.iso
524f9e682fae923c332e0c3e88425ab9636197aeb6d45af80cb82b8e4ff60349  kernel.sealed
d5f5c52bf11a46156a1551bbc2e46525b326d206fcc632a28b5df40106a98382  system.manifest
c10ce9d30d0f0e5c22eebc3f5a08cc8111eadb078b57d1fa0ce82dbc3ea1c326  root.plan
0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32  early.img
94f4287278cd27d73c3fac14e816beb5c25763804fbbaf6728a4047864cc6e22  kernel.base
HOME B
1eafb70b2abd249f467a43a41131d6e49809bc9f035884983c67752f8357c7b0  medium.img
91dae2f620b3acecf138e18f6a922c156fd16779ea371431a9693ce0f515ba6b  deployment.iso
b7d2f81d2c5e510e933e97aa378d842873bf585f4b0b5e2e5f47ea5f4401807f  kernel.sealed
1caaa427a21dcebd62269e658ddd41ee6bebea8f2e55121fdba05a2ad82d275d  system.manifest
df0db2c27832ea45380387194d908f1048be047dc56dbdd424af32a1c0fde0d9  root.plan
0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32  early.img
94f4287278cd27d73c3fac14e816beb5c25763804fbbaf6728a4047864cc6e22  kernel.base
rebase
a89d2a5e6d44ca509a78941b2adcba321353295fddf5671a09daab1178ab69a2  build/esp/EFI/BOOT/BOOTX64.EFI
450f9b3db992e5201408fdf3ede5101a789625f508bf86d7f1c64bda4f1d01c4  build/live/BOOTX64.EFI
f5449c3cbfcd41c91627abbe7f7d43a3d6637b3d3197cb9449c04db2d450a9a3  build/MeridianOS-x86_64.iso
2272ac3c1f2e7efccfe7d9a38b9cf064304e7e71e2ed4e0a176ed1101f0e1ac1  build/MeridianOS-x86_64-usb.img
clean
81480430b290bfaaa36d4d8364592b0ad467768c0cb85b32159df6968bcb80b7  build/esp/EFI/BOOT/BOOTX64.EFI
790d243f7327abcb67ac18f360fffd555bcf209500dc9b93872ade07b7503ea8  build/live/BOOTX64.EFI
b7647b1b3173f8ef1ec50c1f5740a3af2762ccab01818c5a16507a99e1d21f69  build/MeridianOS-x86_64.iso
e1089346449e36da75af8f3d1fe36843bdbcccda02d060f997aaccda94e14dbd  build/MeridianOS-x86_64-usb.img
```

## 过程日志 SHA-256 与结论

早期 a747dd1 开发轮不计作最终样本。初版到第四轮确有链接失败，最终采用有界工作区、显式边界与部署专用编译单元解决，未加入空实现。

```text
20bb213235a327db190cffa7402af5475886a271a6e37af5a50c6c3999625902 base.log 早期对照编译通过
e20e2e67623f876aa06f13e3f1b15e864b5d63909f091f4aa96d3af774f4e0cf initial.log 链接失败：probestack/memrchr/memcmp/长度路径
c8a9c220cac9b00739dbdabf96f551186aecdf16998e9a43325613412832c173 second.log 链接失败：probestack/长度路径
1a5b62b168aeeffd6a6267ec24fef93db4618062a2d3bf94d75f16f92a676e5a third.log 链接失败：probestack/切片边界和长度
f1604768931fdf129162526a417d45018d798239dd26d7ecb2c36fe316ac4434 fourth.log 链接失败：切片长度
15f474b566c74ac75f758cd535acb2e600fc0dc033ff0c0a9d2c391a05448f78 cgu-check.log 独立对象检查仅依赖 memcpy/memset
89cfeec6570843593d1e2b157436b8709e3adf9dfe59e6f7be87ed9b06de0d46 fifth.log 早期链接、宿主及 A/B 通过，非最终样本
71bbeb3b7f7ed2eaee0f4014dc4b146081ab91da3842d4511b1b4cbde32e64e1 host1.log 早期链接、宿主及 A/B 通过，非最终样本
03be8cbc98785fba5f16664d15bb4b485c1460b6f9cac0c43811f40107bb318b fixture1.log 早期链接、宿主及 A/B 通过，非最终样本
793598528f268c36fef3b6fafe62504a74a42e121a6201d0ad9199eaf470638a gcc1.log 早期链接、宿主及 A/B 通过，非最终样本
20bb213235a327db190cffa7402af5475886a271a6e37af5a50c6c3999625902 rebase.log 最终原版/候选部署与普通产品各通过
3ec036f8195409bab1a9bd9113359c3eb75bf29025840a49f16931d8035e1ff5 clean.log 最终原版/候选部署与普通产品各通过
6a3b0826d2ecacaef903000f28371e215ff9b7d18c35f3ca84cfa68fd563eb65 rebase-products.log 最终原版/候选部署与普通产品各通过
57e511ee9565898bb60d706ad1e16a142fc07b34420252bd4a4593f7aec02a31 clean-products.log 最终原版/候选部署与普通产品各通过
f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d host-final.log 最终宿主构建、样本、只读校验与介质、旧工具兼容均通过
a6c4fc6bdc63acae1d2fdd7994b36c85cba4e9fbfda33798ba41d5368f414728 fixtures.log 最终宿主构建、样本、只读校验与介质、旧工具兼容均通过
922afa259e75f15bc6bc8d095687261da646f90fb58f6773f8438f6406e5d73a media.log 最终宿主构建、样本、只读校验与介质、旧工具兼容均通过
05af46e521ea046d8c1240ae453eb6aba48d687b0a718a144cb00c5476b18bf6 old-compat.log 最终宿主构建、样本、只读校验与介质、旧工具兼容均通过
b88a9c772d92497859b363112c3bc584a7c9abb7fb3904062a3cc2b7b9c07e8c docs.log 文档检查通过
cb001de38149c5f691c0da0521097664563f0f0db6fa0fdb7b54f8422f3834c1 delta.log 整件不同；两个 PE 全部差异均与上述范围严格吻合
a4b0f5382865bcf5f2dfb323f76a0c71d802ea29c89b239f7ed95d007334398c trimmed.log 附加两组部署编译通过
238a3e43d7daf9b73f8f24cd5c80f3bf353a4450971b4bf0b01aa2311d5b8015 data.log 附加两组部署编译通过
```

## 双固件、两种布局的真实部署只读验证

2026-12-26 13:33:14–13:33:52 UTC，隔离 QEMU q35、TCG 单核。分别以 SeaBIOS 与 OVMF 启动 A（单根）和 B（独立 HOME）的已封装部署光盘，连接只读传统 Virtio PCI 块设备上的 64 MiB 人工测试盘。两盘都仅含用于核对的固定资料；五个程序位置是惰性文本，不执行。无网络、无其他盘，UEFI 变量使用临时副本。通过 QMP 核对光盘和数据后端的只读标志并逐次重复 SHA-256。测试从停机状态退出 QEMU，不是来宾 ACPI 或 UEFI 关机。

| 布局 | 固件 | 光盘读字节 | 数据盘读字节 | 写入、写操作、刷盘 |
| --- | --- | ---: | ---: | --- |
| A | bios | 524288 | 1085440 | 全为零 |
| A | uefi | 641024 | 1085440 | 全为零 |
| B | bios | 524288 | 1496576 | 全为零 |
| B | uefi | 641024 | 1496576 | 全为零 |

四组均匹配预期卷标识与 8 个文件。均未启动程序，停止前没有启动维护 TTY。关键串口摘录（A/B 二选一卷标识）：

```text
INSTALLED: root IDs matched
INSTALLED: root and HOME IDs matched
INSTALLED: manifest and 8 system files matched; no execution
INSTALLED: root not bound; stopped
```

| 证据（全量仅保留摘要） | SHA-256 |
| --- | --- |
| A-bios serial.log | `8d0280eb5b6ff757637a14421840243cca32687f479e9c408aec549d3b5cc264` |
| A-bios kernel.log | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| A-bios qmp.log | `545cf92cff06a4582db17eecab0cdb752f34d74633e4741a5f6f024cfa3fd97d` |
| A-bios screen.png | `b56cd529a8777fffe0689ce6d8cb18805ae8bc5aca0c5c789fe9619c900a6df3` |
| A-bios results.json | `ee684e02641bc43ee2c6716e0f3c39d785e7d03bd7b5f398164a9c85b541cb51` |
| A-uefi serial.log | `43828a0f22d8a936e9a37e776373396627a19a9519751a498b75a3d64b00657b` |
| A-uefi kernel.log | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| A-uefi qmp.log | `da26cd32402dc3d3df4bba891d95126b8b3438055b66ba660963c40216540a53` |
| A-uefi screen.png | `5db4b1b491526a0064ce3c52c793d4201233addbfaf8fbac663315aac49cfc3e` |
| A-uefi results.json | `1463c0257ba0e6c07e73806578bc498f1d5b374a878f31b27d78811718f64ab1` |
| B-bios serial.log | `75039e1e654cdf6eba8d6b4a30890fbfd1a74899530c2a9501edabb22015ae7d` |
| B-bios kernel.log | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| B-bios qmp.log | `c3d015580be3023b79bf43d11f5fcd23edce2a08820e229ee7ec00c94b822441` |
| B-bios screen.png | `baea62c8eae532eef0ffbc52b0bf21dc472d400b0110b711c3a1e42cbe0c1235` |
| B-bios results.json | `a775cf461465c281d8c21e8f35fcdf5fcf4b9b24084dd5be5cce624cfeb21e1d` |
| B-uefi serial.log | `43337fba1b27ef0ff0208784d666ae06914243ff047168d11a5adec6fedd6454` |
| B-uefi kernel.log | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| B-uefi qmp.log | `4128a9cfad5fc83d60d9af8597d70073e70c51645d4d950337215269eabdbee0` |
| B-uefi screen.png | `af132b27265a2c348eb327be80d6026235fd647e62e29b6baec0182c0c9aad30` |
| B-uefi results.json | `dd483da98739925ab31c432ec0a78e57e2b0a04ab85e70c3598771088dd6d841` |
| installed-manifest-run.log | `867799884f40ba3496be47e6f4bc409308bbb6cee5abba9c4ce57ff7a0b13983` |
| installed-manifest-smoke.py | `288d072c9208ff079b012446305770ca32853c3a81ad47b3b6273830ff1d1f2c` |
| installed-manifest-preflight.log | `7e80ce674cecc8ad6001ac650198d6090ca1d53e32ede3834a0356091c32a5be` |

初次仅宿主 preflight 把人工盘权限写死为 0400，实际已是只读的 0444，因而提前拒绝，未启动 QEMU。预检接受两种只读文件权限后，来宾端只读与哈希要求保持不变，复验通过。

此批没有根目录发布、根切换、服务运行、登录或用户持久写入的证据。两张代表性 PNG 另私下交付，公开记录不上传镜像、原始日志或验收工具。
