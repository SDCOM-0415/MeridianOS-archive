# 真实根卷五角色同批构建核对

主仓提交 `74ed260f7b15ff4c8db295905fb5225c2c94f896`。


2026-12-26 UTC。主仓基线 `a440078ce73cf67f094db3dcafcee2dd7e93ca66`，验收候选 Git tree `8a4a62f5d0bb31bccf7c24f815b73b1bd924c98a`，主仓提交见本目录名。Linux x86-64 隔离容器，Rust 1.85.1（UEFI、unknown-none 目标 core），Clang/LLD 19.1.7、GCC 14.2.0、Make 4.4.1、Python 3.13.5、e2fsprogs 1.47.2、sfdisk 2.41.5。宿主测试不用虚拟化加速；全部测试盘均为自建普通文件，不挂载、不接触物理盘。双固件观测与 PNG 另记。

**结论：五个角色分别匹配独立构建及静态 ELF，未启动任何一个程序。** 没有运行时授权、服务就绪、普通登录或写入能力。文件核对不能代替 S3-INIT 或整个 3A 的验收。

## 构建

- 先在 `3dd460d393b31f8cd0383c11cb19739a0e578294` 上执行 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 native-init native-deviced native-mountd native-mrdsh native-logind`，再从空目录重建 `installed-root-programs installed-root-tool live-resources`。本机仅对裸机目标显式选择同版目标 core，不改变宿主和 UEFI sysroot。
- 重放到上述主仓基线，执行 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-programs installed-root-tool all check build/live/bios-kernel.inc`。部署模板 553472 B 和五个真实 ELF 与前一基线相同。宿主严格工具另加文件槽模式复核，重新验封得到同样的 A/B 记录及 PE。模板中核出五个摘要而不含任何完整角色 ELF。固定工具提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，Make 复核全套缓存；`check` 含 23 项 Python 测试，全部通过。`git diff --cached --check` 和新增行的 29 个相对链接及锚点通过，路线图未改。
- 基线与候选另各自独立构建 `all check build/live/bios-kernel.inc`，不生成任何角色文件。维护 PE 和 Live PE 在两棵树间逐字节相同。维护 476160 B，Live 1018368 B（距 1031680 B 上限余 13312 B）。
- 两边再以 `EXT4_PROBE=0 installed-root-base` 构建，均为 454656 B，不生成任何五角色文件；候选 map 无程序预检符号。`EXT4_PROBE=0 installed-root-programs` 按设计拒绝。**裁剪 PE 的全文件 cmp 不同**：独立解析 PE 调试目录，8 个差异字节均在 CodeView RSDS GUID（零基偏移 424780–424787），其他字节全部相同，不声明此档全文件相同。

### 构建输入与 SHA-256

```text
MRDSYS 1 dev
kernel 553472 fd8f61c9ed31a97b380516de6bfaa4492a6c442ff15e0bb16ee12ea88de524a3
early 4112 0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32
shell 16384 c7e1df58599f7c8972e01ae46937c4c7749d937ef453a97a0b42ea9dd874f11a
defaults 41 9c1217a510b4470bf879d1d2bc0105d23ebbbcd5076204ddb2e1c5c86cf9dbee
device 7293 4dfe3c94e7d21f6e1c25dfce782c67e38fefe4826573d1bd9aff305fc9afba1a
init 8009 91af6ffea46f6075530e36d843b716640e7d6c8a287bafcf544b39c2a750cda0
login 14258 3a462155868b84dfff0376db7fc9d62eb092ab8dcc9646b9643ffad869b5134f
mount 7476 a9fb656dff7f5f7fab1dfbc19253602156a8735696a2539f9a724aabc2e56ea3
license 11358 c95bae1d1ce0235ecccd3560b772ec1efb97f348a79f0fbe0a634f0c2ccefe2c
tty 38130 4916e84fdd4dff6352956f11854cba35950d874b17b92e04d64ca8463f98686e
a8766899073dc3c9a08fb6712ef008e7bd95da1fecb1b1252df71f007455c695  build/esp/EFI/BOOT/BOOTX64.EFI
5212591c237e7a12f1150e9f14907d35949978949083e52592536f385de745ee  build/live/BOOTX64.EFI
d2a05d2ab0f60f1c98f731bda159ed5c87e918fda28b5d506a4e5cd0f0858635  EXT4_PROBE=0 baseline
1bdd580fdd7095bacb23ae930c1d63e5f3a6bc0e9518ba68c52e4b00af3d7bab  EXT4_PROBE=0 candidate
```

## 严格离线封装与拒绝

独占 0700 工作目录。按固定 MRDSYS 布局复制 8 个文件，另行生成预期的 1680 字节正文，与工具结果全字节比较。`mrd-installed-programs manifest < system.plan` 后放入 0444 清单副本，依次按独立 A、B 计划执行 `pack`、`check`、`check-system`、`seal`、`verify BYTES SHA256` 和 `verify-system BYTES SHA256`。文件、封套和接收凭据逐项核实。对静态规划器的安全宿主入口另做直接核对：五个真实程序均符合；LICENSE、默认配置与资源包均不作为程序接收。

宿主对照矩阵共 140 次工具调用（含原通用工具的对照），82 次严格版预期拒绝。正向 A/B 各七个动作。五个程序分别缺一个时 `manifest` 均拒绝。再用错误的真实角色输出分别代替这五项，另对照不同内核、早期镜像、三项资料和版本，共 11 组；每组都用独立普通文件另配一致的计划，七个严格动作全部拒绝，不产生半成品。通用封套仅用于对照，不代表程序可部署。

```text
REFUSED manifest mrd-installed-root: root/sbin/logind: No such file or directory (os error 2)
REFUSED seal mrd-installed-root: MRDSYS role 5: wrong build or size
REFUSED verify-system mrd-installed-root: deployment build does not match this tool
SUMMARY 140 tool calls; 82 strict refusals; no partial records on rejection
```

两工具沿用相同的错误前缀；上面拒绝行均来自严格工具。

## A/B 人工只读卷

用 `mke2fs -t ext4 -b 4096 -I 256 -N 256 -O none,filetype,extent,64bit,extra_isize,metadata_csum` 及显式 0:0、目标模式生成 8 MiB 文件系统；`e2fsck -fn`、`sfdisk --verify` 均通过。每组一个 64 MiB 稀疏 GPT 普通文件：A 的 /home 在 ROOT，B 在另一实际分区，ROOT 内的 /home 为空。按独立凭据执行 `make VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-iso < root.plan`。逐一复读 El Torito 项，BIOS LBA 34、UEFI LBA 314。xorriso 提示 ISO 主文件系统中没有另放 EFI/BOOT 目录，实际使用独立 ESP，不外推普通 USB 引导。

链接项目真实 GPT、ext4、模块注册、VFS、BearSSL、部署读端、严格 ELF 规划及输出代码。Rust `-C opt-level=2 -C panic=abort -D warnings`，C 分别用 `gcc -O2 -fsanitize=undefined -fno-sanitize-recover=all`、`clang -O2`。宿主适配只提供 BSP 上下文、清单、几何和只读文件传输。A/B × 两编译器 × 下列四组共 16 次，均符合预期，逐次读盘前后 SHA-256 相同。位图按角色编号减一置位，读数是宿主 4 KiB 页调用次数，非来宾 I/O。

| 输入及末次复核 | checked / elf / paired | 结论 |
| --- | --- | --- |
| 五个真实程序 | 61 / 61 / 61 | 一次预检 A 177 页、B 232 页；重复调用一致，无授权 |
| 同上，规划后末次库存不可用 | 61 / 61 / 61 后归零 | A 177 页、B 232 页后丢弃结果并撤销视图 |
| 互换真实 deviced 和 mountd，再重算通用封套 | 61 / 61 / 25 | 两项格式都正确，但各自角色均不匹配 |
| 旧版仅 init 加四项非程序文本 | 61 / 8 / 8 | 仅 init 匹配，不能替代五项 |

另在完整读回后、规划前让库存不可用，确认返回整套零报告、已有句柄 STALE、恢复库存也不会重绑。拒绝对照只在宿主测试，不做启动盘。

```text
PASS ROOT A programs checked=61 static_ELF=61 build_matches=61 reads=177 grants=0 execution=0
PASS ROOT B programs checked=61 static_ELF=61 build_matches=61 reads=232 grants=0 execution=0
INSTALLED: ROOT static ELF and build matched: init mountd deviced logind mrdsh
INSTALLED: no service grants; launch denied
INSTALLED: storage view only; no services; stopped
INSTALLED: missing matched program build: mountd deviced
PASS final inventory unavailable; revoked and zero result after 232 new page reads
```

上段末两行为独立拒绝对照。介质 SHA-256：

```text
A
ba9d3caa13e8b627152acb61cc3fc31a3b7f3c13122b242d7ec97bdd53e769f0  medium.img
51573a21ee733bd7bb6a10f251eff882f349b6ff7ea6c7cb8a680e8adc35e7a6  deployment.iso
faaf6873ab0a7310e0f22f76abebaa5a6af52515d8db89e74bb50ac2b474187e  kernel.sealed
b544aa43d9ba4beb09eadd87d337a71dcbb497847b5097d514e0f83ff0f19b69  system.manifest
B
b902ea5ddca3a765ef0b3537917ea1958c9af1d839757d2ebf50c5ad12d789b5  medium.img
5f34f802a96e1aec18340e82403af9601cf40da36eb6b53033535dfb2e966653  deployment.iso
2c6c2ea8343526a3b077599df1eee63edba774d39f5893b4dd7ef060ce6b6b3e  kernel.sealed
b544aa43d9ba4beb09eadd87d337a71dcbb497847b5097d514e0f83ff0f19b69  system.manifest
```

## 过程中未通过的检查

- 起初同一输出目录误并行启动两次 Make，Rust 临时对象冲突，`could not copy ... ext4-system.obj: No such file or directory`。不采用该轮结果；换空构建目录用单次 Make 重跑成功。
- 首轮人工卷环境未载入 e2fsprogs，`FileNotFoundError: mke2fs`，尚未生成可用测试盘。载入本地工具和配置后重新从头生成并复核。
- 裁剪 PE 原始字节对照不等，差异定位和验证边界见构建一节。

## 各轮完整日志 SHA-256

只列摘要，不提交原始日志或可再生产物。base、fixture-setup 为上述失败，tools 为并发轮未采用的另一进程；clean 和 latest 为正式重跑。ext0-rejected 为配置拒绝，matrix、old、swap、late 结果按上述预期判定。其余为通过的构建、夹具或核对。

```text
0607d7799064440e2d6b8f056577004430b1ae9196a26339fe8526cf719b3d89  base.log
9b17933bfeb5afba90ed83f0825a6f0897fb0d67280546021a8b12b2ec4b7018  build-clang.log
71bbeb3b7f7ed2eaee0f4014dc4b146081ab91da3842d4511b1b4cbde32e64e1  build-gcc.log
f2c01f152a53a339ba611b93ca2375a2477829e45fb57731505741b02e9cb10c  checks.log
a5b68fcb3c1c6ad01b73749320c35899a47348697b0170b98741b17bb325717b  clang-A.log
ac8222a07470c46a87c374bf3faadb0feebaf2f02df52420338782996077f1f8  clang-B.log
a4d73fc1a1f522c1260ac309e28a43793743ab449c67a186c631bbfa61bc5eab  clean.log
eadfda35aad8034f8083cdf234eeec96b3327741330b9148fd510f5f6918428e  elf-host.log
5f65564ba8f67d6dcca8c0f00abbe5b10dee3783a508645fc13a7a1ffa8bb807  ext0-baseline.log
78f9dea91682596af559d8419d844c7797de264afe6b660d654fc5b95fcebe6e  ext0-control.log
0e8d38fc10b276997e736df8f8bd4bf45e02170c122fc1689387f537f9827e32  ext0-iso-source.log
fbbc79c7415f0461941b71e1a6c576fd5550c6f3cc61dea10dd100440bdb7a8a  ext0-rejected.log
a334fd6056acee84ed81b52ca4ed8c0dc198ae1c69bb1de6eb806bd67dbacce0  final-clang-A-good.log
cd05edfc520a9351c31f7aa778a9b59b33c93378b90db2d73cefb1a814f839a8  final-clang-A-late.log
7b7e23793fc6643d3f95cd5c99af6589c9c30f679d6d860524089bcc78051cb5  final-clang-A-old.log
51548e47a05079cc26e7a9fcb3e24d631b5230015d97a5dd641f5bc4e5f2ae18  final-clang-A-swap.log
26d7cfd29238a61962962221c9e46dcd8e324f50bd1808a961ae19f143486dbc  final-clang-B-good.log
a084b261278df39b99d318e5696f30a203743b0817944faaa64eb664376c35cd  final-clang-B-late.log
57f1d4ba6caf230b6bb16254f5d738497118e7aadae862d9bab2bc7c17ce1be0  final-clang-B-old.log
087f456c64b57df3e9c4d9164675b018a218d3a77997bf7ae3ef8ecf53ecdb05  final-clang-B-swap.log
a334fd6056acee84ed81b52ca4ed8c0dc198ae1c69bb1de6eb806bd67dbacce0  final-gcc-A-good.log
cd05edfc520a9351c31f7aa778a9b59b33c93378b90db2d73cefb1a814f839a8  final-gcc-A-late.log
7b7e23793fc6643d3f95cd5c99af6589c9c30f679d6d860524089bcc78051cb5  final-gcc-A-old.log
51548e47a05079cc26e7a9fcb3e24d631b5230015d97a5dd641f5bc4e5f2ae18  final-gcc-A-swap.log
26d7cfd29238a61962962221c9e46dcd8e324f50bd1808a961ae19f143486dbc  final-gcc-B-good.log
a084b261278df39b99d318e5696f30a203743b0817944faaa64eb664376c35cd  final-gcc-B-late.log
57f1d4ba6caf230b6bb16254f5d738497118e7aadae862d9bab2bc7c17ce1be0  final-gcc-B-old.log
087f456c64b57df3e9c4d9164675b018a218d3a77997bf7ae3ef8ecf53ecdb05  final-gcc-B-swap.log
9b17933bfeb5afba90ed83f0825a6f0897fb0d67280546021a8b12b2ec4b7018  final-host-clang.log
71bbeb3b7f7ed2eaee0f4014dc4b146081ab91da3842d4511b1b4cbde32e64e1  final-host-gcc.log
1f7392ce454ce642ec6bb3bef30b649cd38ccec8d1e21563eeec56ada4447704  fixture-setup.log
db1d9a7b83df14c4727e065b582ad675195babe9fca2ee128ff28b6854bd2edb  fixture.log
a5b68fcb3c1c6ad01b73749320c35899a47348697b0170b98741b17bb325717b  gcc-A.log
ac8222a07470c46a87c374bf3faadb0feebaf2f02df52420338782996077f1f8  gcc-B.log
b70cba0bee7f49c2f48b592f3b839ba74fabb17b3a1ca40143d1c0b0db26c059  iso-A.log
05397e646191e440bc8d26b569cc824c4be1262c2a899d0d0f1f53f1afcd03ea  iso-B.log
f4e7f5c6917f8762d82519f7a21d1fc8324e5ff7facab0531bbd61fdff075402  latest.log
13b84b7a59342500ccd068e9c444cdc750d2799f2fac1c6caedbbf3442615df7  matrix.log
76d84d45c6ef32d30b27f93ef14a4d12d94d0f45bf1ac99f1cc666f50ef4a9a0  native-build.log
28a4442e9a8f01e110011f3c54e54bf2d590f35ee0c31f168eec436d1695e5b2  native-digests.log
7bcc751fdac730f35e6482e6485081d2972acd45782a1693b98a9015cb8f9768  ordinary-baseline.log
fb6516a0193a2e7e82fe6b35c19401fe67c41e83cfd3f8e2478f93730bbdf696  ordinary-iso-source.log
3d9f61c98d3e8b884ac620c60bdbdb795aeb19aa14d497b7173f9098bea5bc1e  swap-build.log
1f3d09765d2bd87fcd4d8d04562d8a4601abae06565e0653c417f9cd417ddc4e  tools.log
```

## 四次真实来宾：核对五个真实部署程序

隔离 QEMU q35、单核 TCG；两种布局分别由 SeaBIOS 和 OVMF 启动。单一 64 MiB 人工 GPT/ext4 数据盘仅经只读传统 Virtio 接入，不联网；启动光盘、数据盘及其前后摘要逐项确认，无写入或刷盘。来宾执行只读检查后停等，模拟器按 QMP 退出。最终受测树 8a4a62f5d0bb31bccf7c24f815b73b1bd924c98a。

| 布局 | 固件 | 光盘读字节 | 数据盘读字节 | 写/操作/刷盘 |
| --- | --- | ---: | ---: | --- |
| A | bios | 581632 | 7423488 | 0/0/0 |
| A | uefi | 708608 | 7423488 | 0/0/0 |
| B | bios | 581632 | 11215872 | 0/0/0 |
| B | uefi | 708608 | 11215872 | 0/0/0 |

五个角色均为本次真实构建的静态程序而非惰性文本。来宾从已发布的真实 ROOT 读取它们，逐一校验清单、ELF 计划和各自独立构建摘要；init 为 8,009 B / 2 段 / 2 页。四组均无缺项提示，也没有服务授权或用户程序运行。关键串口摘录：

```text
INSTALLED: ROOT /sbin/init build matched; bytes=8009 loads=2 pages=2
INSTALLED: ROOT static ELF and build matched: init mountd deviced logind mrdsh
INSTALLED: no service grants; launch denied
INSTALLED: storage view only; no services; stopped
```

| 全量记录 | SHA-256 |
| --- | --- |
| A-bios serial.log | `facdd6996fadaeb6bef871b3b955e9d02a352fb2c4a817ed9853229a4ad53126` |
| A-bios kernel.log | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| A-bios qmp.log | `e4166b11f62d56d5bf40774fd4eb07889967a9c4439995a75b6d7f506a468fbb` |
| A-bios screen.png | `8177cc34329ba94c463e9df7d03440ec3fe649dc0fbf08afe93762ae96e5ce9c` |
| A-bios results.json | `d7fba8dc16263fbe7bab64c2066a1f1a123b6cb69f794266bf2594f480bb690c` |
| A-uefi serial.log | `9a2a751803995c22adc97f617ac1184b14242835c43a5ad95e653e4b97e23ef9` |
| A-uefi kernel.log | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| A-uefi qmp.log | `c4ed045b558bc1d3608c57611592a02055e2713a53c101f2bf6bd1269bf3a2a8` |
| A-uefi screen.png | `755453244bc5c377c5307577815646b6220e89dd122d910b4358ea62c9217b6e` |
| A-uefi results.json | `716552274b061a2ab635268c27041fa02de75187eddaf999174b733fa08f48b2` |
| B-bios serial.log | `24b371f4b923381aca377bd1decead22f346f63d803e71414b4602bb5003e501` |
| B-bios kernel.log | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| B-bios qmp.log | `a34cb65146a4c5b51b6db81de623c836f5cee8f4988f1d1c0c54c64bbbfbf548` |
| B-bios screen.png | `66b2894c804edd93f784344535d777424bfc5119ed8f7503655f899e674236f4` |
| B-bios results.json | `2bd91130038ececf7ffe383b0c85af3936bc30de10d89bd912a62251e683de03` |
| B-uefi serial.log | `3cf9301da217cebebdfea96f43becfa184ef9d47aae809e89f5b9abe4db90f39` |
| B-uefi kernel.log | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| B-uefi qmp.log | `5cd466301362006cea22d049d11e15221660ee87459835d6fdd03118a34597c6` |
| B-uefi screen.png | `ed2914b991de648b6a79ece85d5a6408156e76950b440228951cea9322dc104e` |
| B-uefi results.json | `0bce374c4981fc9eb7bdfc942067bdc33df22d57e25e65704cafd36c6bfb0375` |
| installed-five-role-preflight.log | `a87481c393c571b5a60b7c4223f6d2ce4be0d73dcfd40f49461c17d60769d961` |
| installed-five-role-run.log | `87990e886b25cc20f4ba70801302196e1dd48919fdb83e7a39a07cfa61e4c1c4` |
| installed-five-role-smoke.py | `f0693146e9eb00cca16ecf1c4081f4052b5f0f69ab67642a2c24510e248a9a3d` |

没有执行 init、服务、普通登录、Shell 或持久文件写入；五程序能够被核对不等于可启动。代表性 PNG 私下交付，公开记录不含任一镜像或全量日志。
