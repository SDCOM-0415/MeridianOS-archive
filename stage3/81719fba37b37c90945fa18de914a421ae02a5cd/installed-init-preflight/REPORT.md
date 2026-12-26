# 部署只读根的 init 映像预检

主仓提交 `81719fba37b37c90945fa18de914a421ae02a5cd`。


2026-12-26 UTC。主仓基线 `6ff04818aaa819b570d00d681b3f9a0b54c74ba2`，候选 Git tree `0d739ed62022ae3d2523de1ac0a5f4a799c4b46d`，主仓提交以本目录名为准。Linux x86-64 隔离容器，Clang/LLD 19.1.7、Rust 1.85.1、GCC 14.2.0、Make 4.4.1、e2fsprogs 1.47.2。宿主验证不使用虚拟化加速，未挂载卷、访问真实设备或执行目标程序；双固件观察与截图另记。

## 构建与比对

- `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check build/live/bios-kernel.inc installed-root-base installed-root-tool live-resources` 通过，含 23 项 Python 测试。另从相同源码树空构建目录复跑前四个目标，用 `cmp` 核对维护 PE、Live PE、部署模板、native-init 和 early.img，五者均与候选逐字节一致。
- 维护 PE 476,160 B、Live 1,018,368 B，与基线两者分别全文件相同，Live 距 1,031,680 B 上限余 13,312 B。部署模板从 549,888 B 到 553,472 B，含构建摘要，不含 init ELF 正文。另以同组参数构建 `EXT4_PROBE=0 installed-root-base` 得 454,656 B，不构建 init、无程序预检符号。`git diff --cached --check`、新增文档相对链接及有关锚点通过；路线图勾选未变。

## 只读输入与范围

- 独立普通文件夹具按 MRDSYS 固定目录、单链接、0:0、模式和摘要准备。经 `mrd-installed-root manifest/pack/check-system/seal/verify-system`，使用 `mke2fs -t ext4 -b 4096 -I 256 -N 256 -O none,filetype,extent,64bit,extra_isize,metadata_csum` 生成单组 8 MiB 文件系统文件，`e2fsck -fn` 和 `sfdisk --verify` 核对。每组为单个 64 MiB 只读普通文件，A 在 ROOT 内使用 /home，B 另有 HOME。部署光盘按各自独立凭据执行 `make REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-iso < root.plan`，两个 El Torito 项复读核对通过。xorriso 提示 ISO 主文件系统不另附 EFI/BOOT 目录，使用独立 ESP，不宣称普通 USB 介质。
- 宿主适配仅提供 BSP 上下文、块设备清单和只读普通文件传输。Rust `-C opt-level=2 -C panic=abort -D warnings`，C 侧分别用 GCC `-O2 -fsanitize=undefined -fno-sanitize-recover=all`、Clang `-O2` 链接项目实际 GPT、模块、选择器、ext4、VFS、BearSSL、严格 ELF 规划器、部署读端及输出逻辑。三个输入组各 A/B × 两编译器，共 12 次宿主流程。设备适配仅以只读方式打开，前后摘要相同。以下读数为宿主适配的 4 KiB 页读取调用，非来宾 I/O 计数。
- 正向：`/sbin/init` 来自本次 native-init，0:0、0555，8,009 B / 2 段 / 2 页；其余四个程序路径只含非程序文本，明确预期拒绝。完整复取及两卷末检后 checked=61、elf=8、paired=8，数字是 MRDSYS 角色位图，不是程序个数。一次复核 A 164 页、B 204 页。重复核对结果一致。再让宿主适配在复取后报告末次库存不可用，整套输出归零，旧快照 STALE，恢复库存也不自动重绑。
- 对照：五项均为文本时分类 61/0/0；同一 init 源码以 `make INIT_OUT=build/native-init-comparison 'INIT_FLAGS=@"sdk/targets/x86_64/clang.rsp" -std=c17 -Os -mno-red-zone -fpie -Isdk/include' native-init` 独立构建，9,883 B，摘要 `f575b6b795d71cb5fda3bc1e508413f49dac207428416e7f7c70fa93ed04cb43`。该批清单匹配且格式正确，但并非部署模板绑定的构建，得到 61/8/0。两个对照均只做宿主检查，不生成启动光盘。
- **没有服务授权，不建立可运行进程，不验证用户态 init 或服务就绪。** 只读视图和检查结果不能替代正常启动、持久账户或登录。

```text
INSTALLED: ROOT /sbin/init build matched; bytes=8009 loads=2 pages=2
INSTALLED: /sbin/init sha256=
91af6ffea46f6075530e36d843b716640e7d6c8a287bafcf544b39c2a750cda0
INSTALLED: missing usable static ELF: mountd deviced logind mrdsh
INSTALLED: missing matched program build: mountd deviced logind mrdsh
INSTALLED: no service grants; launch denied
INSTALLED: storage view only; no services; stopped
```

## 介质 SHA-256

```text
A
d5ee34232bdd300b63c0c6342170a090bdb0ac5a822d2bece1b84eaa25935013  medium.img
8168e960a5032a0e33a3e5ec5786dfc9392f2322a9cbed7a8837c61700a06d06  deployment.iso
e59c887d93543e04212a28464451954c1b894aff904473cce404e86e447fbfb2  kernel.sealed
e07124e6ae58b3807fb4036a53296188171582d7a43cf9ea5346cf61bf220245  system.manifest
B
adaf6bcb7e1eb856d752c589b33cc2c407ae952b74d3f7671cb3d530bd4f85af  medium.img
23e64e54b748ebe7cd6475dc4d03398aee1bdeaf2951298f334668c80f859358  deployment.iso
6d5a7a4fba83e6fdbb14b0ecb1410e35a69601dfa8fa4b84ae58309923108dc7  kernel.sealed
a210d53f8e861a9aee5e0908e4e6bb890068dc55d7345a8f1fef54cd9d3d8fac  system.manifest
```

## 迭代和完整日志摘要

最初一次本地命令直接调用无执行位的临时构建包装，返回 Permission denied，改用 bash 后通过。早期适配放在共享模块源码时，构建和测试通过，但与基线比较维护 PE 差 7 字节、Live 差 19 字节。将适配移至部署专属读端后，两者全文件比较均通过。早期 4ce153d 试验和中间构建不是最终交付依据；最终依据为 fresh-build、fresh-compare、final-comparison、noext2、fixture-final、media、controls 和 layout-check。只保留摘要，不附完整日志或中间件。

```text
14ec584df703da088047583d61e8a21ca6bb953e2b689ebaf2511251dcd7fa25  alternate-build.log
85127c0bd15578684c42ed0461c38334010ea22c65543fab857a8d06004d8b4a  base1.log
9576404ed183a7606238dab0e4dbb72bf083197c0937596c394501e12997150d  baseline.log
4354b5ffaa6e361dda6433f55bf98c76ca07bf4e9bec1f555e45789ef1dd2cc8  comparison1.log
c89b215bc83302b08ff928cafd80673a2ff1ad965bd362e1dc23641fea100835  controls.log
633e4857903a838ea3ca376d00b79f30160eb6bf2545de759de96aa657575d12  current.log
b536e71bbfe27b2738f9bae6e6ec656f10ad1a51596b50ba1381806540cd400a  current2.log
67259f9e18a26882ade756daaef225d9b3de6963e4fd3ae96e3dca1fb434f61f  final-comparison.log
107a388c25fdc27f39ea0129b2c8a07ef11737fa41e951ab1db162293cd09ca8  fixture-final.log
149c330dab99cb41b7f652e726518481fb9d28563313cbe454e5d7fc79d572f0  fixture1.log
c62414b3150b4212196b61dfe1e8918fccb8155cdb6dad9874cc71479cec27b9  fresh-build.log
3ce33635b9baa2fe2271314f2469eb3e14a6098ee8beb46b8f378caa56b65844  fresh-compare.log
9b17933bfeb5afba90ed83f0825a6f0897fb0d67280546021a8b12b2ec4b7018  host-clang.log
71bbeb3b7f7ed2eaee0f4014dc4b146081ab91da3842d4511b1b4cbde32e64e1  host-gcc.log
71bbeb3b7f7ed2eaee0f4014dc4b146081ab91da3842d4511b1b4cbde32e64e1  host1.log
d4d2bcdd36e6b73147ac0267b99c1f72218248f59a70d56db9b14bed0b0fa528  inputs.log
2aef418d733218d9e610b2cbd5bbb88299aab3164af9a77f9f9e76fbb0567b39  inputs1.log
d143fcb142a53efcace537716e5e2920b884d7d72082f04fcd8e7fd3efacef5d  layout-check.log
dfa50b08058b2e113fa8c505a0e9f8690183f8cd88a83985a11e96459b42182e  media.log
76cc11eeb8baba3580b7e0b5ad751bf5073088b410407c969cde3c8465e5a02f  noext.log
23a3a3081590d0499fab3cc4bd572ee2811d0d73ff65a6b8fa52c7ae073c64cf  noext2.log
82ae2c766da61c1293e3e62f9a9a49597a76abc0b72d9fd6f5e2767946f4fd93  run1.log
798a49697e0f00acbec31344c4cd69655fa46ba938557d427e15b887e42a0269  rust1.log
```

## 四组真实来宾：从根卷核对 init 后拒绝无授权启动

隔离 QEMU q35、单核 TCG，独立 SeaBIOS/OVMF × A/B 四组正常冷启动。光盘与唯一一块 64 MiB 人工 GPT/ext4 盘以只读传统 Virtio 接入，无网络；每次前后两种介质 SHA-256 相同，QMP 验证光盘和数据盘均只读、写入和刷盘为零。来宾主动停在只读存储观察结束态，由 QMP 退出模拟器，不称为来宾关机。正式受测树 0d739ed62022ae3d2523de1ac0a5f4a799c4b46d。

| 布局 | 固件 | 光盘读字节 | 数据盘读字节 | 写/操作/刷盘 |
| --- | --- | ---: | ---: | --- |
| A | bios | 581632 | 7151104 | 0/0/0 |
| A | uefi | 708608 | 7151104 | 0/0/0 |
| B | bios | 581632 | 10697216 | 0/0/0 |
| B | uefi | 708608 | 10697216 | 0/0/0 |

实际来宾通过已发布的只读 VFS 按 ROOT 读取当前构建的 8,009 B 原生 init，并与独立摘要和系统清单核对。A/B 均为 2 加载段、2 页。缺少真实可用程序 mountd、deviced、logind、mrdsh；四个测试角色位置不是可执行服务，未获得任何服务授权。没有启动 init、服务或 Shell。串口关键段：

```text
INSTALLED: ROOT /sbin/init build matched; bytes=8009 loads=2 pages=2
91af6ffea46f6075530e36d843b716640e7d6c8a287bafcf544b39c2a750cda0
INSTALLED: missing usable static ELF: mountd deviced logind mrdsh
INSTALLED: missing matched program build: mountd deviced logind mrdsh
INSTALLED: no service grants; launch denied
INSTALLED: storage view only; no services; stopped
```

| 证据（全量仅留摘要） | SHA-256 |
| --- | --- |
| A-bios serial.log | `409de8397b242f5b936e8993ac3bc6d570cd81f0bd7afa05d835bf3dab312c9f` |
| A-bios kernel.log | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| A-bios qmp.log | `1afbb2de60ce7f1dd04fb2ac22590baacb774fce9f2c53f5c623b091ca813642` |
| A-bios screen.png | `f5d9c3d5264c08d4536a7fbf157676159872b37dacb6bedae00ec0d047403a81` |
| A-bios results.json | `93e990cc3137f2e634d4423d049a857b8df67ecf0342cf4ef3454a3e29288c35` |
| A-uefi serial.log | `0e555a3c44216195e32eb571d9f9830ac767a3198ad367b563195f23bf2dd615` |
| A-uefi kernel.log | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| A-uefi qmp.log | `245628125c7f9abc1a1f2300476aa4636f888e28257f278019c7b800e282d2b0` |
| A-uefi screen.png | `fa0dd48f3031e56aa5bc4cfe7857befe7370fafe7cefe98b41dbd3a7808e0055` |
| A-uefi results.json | `7436ca67a5f2b65e48e6d77f57f48dd651bdee38e9e0661e5688c7c72024f44d` |
| B-bios serial.log | `12da1daccb5580e9fede6ade398441fd79bb79d2312272649a673d59bca4003d` |
| B-bios kernel.log | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| B-bios qmp.log | `ae09a7117e74a2021f25543b555d0d0dd10876806a3b54e7c5907ab04148aae2` |
| B-bios screen.png | `0721940e66912e865dfc1b84268ca34176c7bab3bb397b229f8737851aff77c0` |
| B-bios results.json | `48d7555d9459b8ed422c174e41c354c54e928a93c58d21ec4a5693fb837ddf70` |
| B-uefi serial.log | `4d96378095d2d46276a06ba9f66b597390a9ef3e51fd88e7c38251b04893f910` |
| B-uefi kernel.log | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| B-uefi qmp.log | `a41ee32226e92fa437c00bb0b687afd1606c2fe7531275f82bb34420a425f572` |
| B-uefi screen.png | `459e695b9df2a9821361f9dc55785cefc5115048a20ff91e6f11ec8838016bbe` |
| B-uefi results.json | `e5c1814aa9a5046b6ace833b009ff46412e6d6e40fe194d167af8e86904749b3` |
| installed-init-smoke.py | `fd910590eb3f18b16c16e401a37efad6ea9cd7b03cb8c79193cceb370dfbbb7e` |
| installed-init-preflight.log | `09d0c924765f84d464d3025676d3b821122457a7ed3449be12ab2927080f9690` |
| installed-init-run.log | `45b3bba2afcaff9d1d4e9538fae59d0ed32ca30e8bed7ff9f8242e25f98e61f6` |

不证明已启动任何用户程序、登录、持久文件后端、一般介质挂载或独立硬盘引导。两张代表性 PNG 另私下交付。
