# Meridian OS 3A：可选的可复现构建，候选树实测

2026-12-24 UTC，Debian x86-64 隔离宿主，QEMU TCG。此包是**特定候选树的验证记录**，不是发布物、远程 CI 结果或 3A 整体验收。仅修改 Makefile 和中文 BUILD.md，不改默认开关、系统源码、固件布局、模块或容量限制。主仓若用不同提交元数据落地，应以父、树和补丁核对是否等价，不能将候选提交冒充已发布的 SHA。

## 输入与范围

- 主仓 KSL-SERVER/MeridianOS：父提交 [f93781b30445c609c0c19268be6288d7e54acfdb](https://github.com/KSL-SERVER/MeridianOS/commit/f93781b30445c609c0c19268be6288d7e54acfdb)，父树 31f5a6304759f9f12d8f9161d68bef14a589488a。候选本地提交 `ea19b3c2b5cdfea561d45de96b9c9ca83f7991a0`，树 `9de86717d18958d600c117ff583a2ac61f616930`。记录见 records/candidate-commit.log、candidate.patch、source-check.log。独立父检出应用补丁、git write-tree 与候选一致。没有携带 .git、原始提交个人元数据、可执行映像、PDB 或工具缓存。
- 两份独立干净检出均使用 VERSION=dev、原有默认模块、相对 BUILD=build、显式 SOURCE_DATE_EPOCH=1798050328（父提交时刻，2026-12-23 18:25:28 UTC，**不是**候选提交的时间）。在同一台主机、同一工具安装目录、调用名称、用户与 umask 0022 比较，固定 UTC、C locale。没有证明跨工具路径、版本、UID/GID、umask、宿主或任意功能组合相同。中间 .obj、仪器日志、测试二进制和截图不在七件承诺中。
- 宿主 Debian 13.7 容器。工具来自 Debian trixie 13.8 已验签索引（2026-11-21），在工作目录单独解包，非替换系统。GNU Make 4.4.1，GNU grep 3.11，GNU coreutils 9.7，Clang/LLD/LLVM 1:19.1.7-3+b1、NASM 2.16.03-1、mtools 4.0.48-1、dosfstools 4.2-1.2、xorriso 1.5.6-1.2+b1，Rust 官方 1.85.1 与 x86_64-unknown-uefi。记录和包摘要在 pins/、records/final-environment.log 与 records/vm-*.log。这里锁定两组对照的共同包，不推断此前各轮使用了相同二进制。
- 存档仓 SDCOM-0415/MeridianOS-archive：固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，先从 GitHub raw 按主仓逐文件核验 11 项，再在每个干净 build 下只放入该组工具并运行 make tools 复核，无本地补丁。只读 Live 驱动脚本 boot.py 和提取工具 verify-media.sh 出自该仓 [固定存档树](https://github.com/SDCOM-0415/MeridianOS-archive/tree/268a37e0a5b6bb5b25817a6ccddaa479f17b6931/stage3/f93781b30445c609c0c19268be6288d7e54acfdb) 的 disk-info-validation.tar.gz；整包 SHA-256 `8090d21f07e8c295bb1874e25f59ef3ac5b07fe92bd385ed9db10595017cb52e`，包内脚本摘要见 records/helpers.SHA256SUMS。未复制到产品树。
- 前置宿主实验包 repro-host-f93781b.tar.gz 的 SHA-256 为 `9294d389f419cbb64f774c80d8038857b69612f8ede929a8069f154a4843df8a`。该实验把 epoch 只交给封装步骤；**本候选**对整个构建导出 epoch，两个 PDB 各保留 46 处该秒数，七件选定摘要应以本包为准。未对成品补写、剥符号、归一摘要或用同一文件冒充两次输出。

## 复现步骤与结果

先在原父提交的独立干净检出中确认补丁和树。若已有候选提交，可直接在两份相互独立的检出中核对 HEAD^{tree}，不再应用补丁。

```sh
git apply --check --index /path/to/records/candidate.patch
git apply --index /path/to/records/candidate.patch
git write-tree                 # 9de86717d18958d600c117ff583a2ac61f616930
make --no-print-directory -j3 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 tools
make --no-print-directory -j3 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb
```

1. records/one 和 two 来自分时、异长路径的两份独立干净检出。one 使用命令行参数；two 将 REPRODUCIBLE、SOURCE_DATE_EPOCH 通过环境传入，另设 TZ=GMT+8、LC_ALL=C.utf8 验证覆盖。两组七件均以原始文件 cmp 返回 0；records/cmp-one-two/comparisons.json 与各组 run.json、SHA256SUMS 可复查。复建时保持本次工具安装路径才能预期同一组绝对摘要；不同安装路径应重新比较自己的两份原始输出。
2. 同一绝对路径先做 old（原父）和 new（新默认）的两次干净检出。之后在 new 的同一目录**不清理**依次切换 enable → repeat → first-date → last-date → return → off。原父、新默认、显式关之间两份 PE、两份 PDB、Legacy 均相同；默认 ISO/USB 保持原来的非固定时钟，仅 FAT 卷号、目录时间与 ISO 日期范围出现差异。enable、repeat、return 均复得 one 的七件；原样重复构建不重写七件，也没有重链接或重新封装。两个端点 315532800、2147483647 均完整构建并实查日期，FAT 以偶数秒记录。边界值相互对照七件都不同，不能把“比较不出差异”当作证据。
3. 9 次正式 all check iso usb。每次执行 5 个宿主测试程序和 23 个 Python 测试；Python 中模拟加速器测试不算真实虚拟机。另一次 repeat 只跑 all iso usb。10 组实查 50 处 Live 载荷、20 次 fsck.fat -n；独立校验双 FAT、目录簇链、Legacy 嵌入、内嵌 PE 与 5 个校验值、MBR/活动 0xef、El Torito 双引导目录、boot-info-table、ISO 时间及两个卷。详见各组 validation.json、verify-media.log、catalog.log、fsck-fat*.log。
4. 两份 PDB 均有类型、行表、全局和公有符号及匹配 PE 的 GUID/age，普通 570 个过程名与 7,836 条行映射，Live 580 个与 8,427 条，各 47 个非空 S_OBJNAME；逐项比对原父的过程名、行表、源文件校验记录与符号分类。开启时虚拟根 /MeridianOS 可由调试器 source-map 映射回检出路径。未实测交互式调试器。开关改变原始 PE 的范围仅为 CodeView ID 及 Live 内嵌普通 PE 和衍生校验；未把这些差异扣除后再比较。
5. 输入检查 74/74，包括 45 个 epoch 负例、10 个布局负例、9 个开关负例和 10 个正例。拒绝越界、非十进制、前导零、空值、换行、尾空白及不支持的 BUILD 等。检查针对 GNU Make 实际接收到的变量值；不将其描述为限制调用方执行任意 Make 代码的沙箱。
6. 独立审查重读 312 次原文件（260 个状态副本、52 个启动后产物），其中当前启动前后 2×26 个文件 SHA 和原 mtime 不变，再次执行 63 次文件对照。每个 *.cmp 为 cmp -l 的一基十进制偏移与八进制字节；完全相同以 comparisons.json 的 cmp=0 及各自原始 SHA 为准，cmp=1 是预期的负对照或未固定的原封装日期。只对不同的非 PDB 文件保存逐字节偏移清单。

| 候选开启、固定 epoch 的成品 | 字节 | 原始 SHA-256 |
|---|---:|---|
| esp/EFI/BOOT/BOOTX64.EFI | 477696 | b62e7025bbf600d0c5ab0af0857e8aedf33d3857992bed58cebcf42815fb5418 |
| kernel.pdb | 1011712 | 515d3c539aaab3e6521609b66b288e2009816fc7ad60f8020f3b56d2ff2f5ada |
| live/BOOTX64.EFI | 1020928 | 241ea5d23f1240c3c8e882ae086af6ea360a5c3aa2adcefb520ce23a049c6c76 |
| live/kernel.pdb | 1040384 | b36a5620bf88ffccd9f0bfef7592fa11f136155f8fca1258d9617bf914468cc0 |
| meridian-bios.img | 1048576 | b0e7a8eb2032fc6757b5e3c9fb3cccd72333b922faac96d3bc525253a99539e1 |
| MeridianOS-x86_64.iso | 20264960 | 0c25a51a27f939a009af2cd55c520656c4dfa2319f8e6791c3eb79a7d3c8533e |
| MeridianOS-x86_64-usb.img | 67108864 | 7a4813c16d16209b35588b029a358bccc9deef40e6919f9855b09353fcc23330 |

Live 1,020,928 B，BIOS 上限仍是 1,031,680 B，余量 10,752 B。ISO FAT16 SHA-256 为 22d6bccaabacd2aa9391e26cb38abe9c98c3cd914053962a6799e617f02d4d52，卷号 6B2C-1218。USB FAT32 SHA-256 为 f5ab29ea1096604439c58b263c595401062fc4681202f80c17ba54979b04d8da，卷号 1234-ABCD。

## 实际启动：12 个串行 TCG 客体，52 张实图

05:46:41–05:49:05 UTC；QEMU 1:10.0.13+ds-0+deb13u1、SeaBIOS 1.16.3-2、OVMF 2025.02-8+deb13u1。Q35、1 vCPU、256 MiB、无 KVM，QMP 验证 TCG，无网络、无实盘、无远程显示。独立临时测试盘 12 份，OVMF 变量副本 6 份。开/关分别使用 records/one 和 records/off 的同一批实物，未动产品。records/guests/<on 或 off>-<bios 或 uefi>-<smoke、iso 或 usb> 内有逐条实际参数 args.json、run.json、启动器、串口、内核、QMP 轨迹、stderr 和原始像素无损 PNG。BIOS 为 1024×768，UEFI 为 1280×800。12 个测试启动器均 rc=0；12 个 QEMU 进程均由框架发 SIGTERM 回收，非自然关机，前后无残留。没有执行安装、升级、真机、KVM、其他硬件或长期压力验证。

- stock 4 个：make smoke-bios / smoke-uefi（参数详见 run.json），冷启动、复位、PS/2、TTY 目录独立、VT1/VT2 恢复逐像素相同，专用测试盘真实读写并恢复，末尾按原脚本触发隔离的 #UD（向量 6）致命停止。此处**不是**零写窗口，也非已实现故障恢复。开关间串口只有线程运行次数和 ticks 不同；跨运行画面不保证一致。
- Live 8 个：boot.py <输出目录> <bios 或 uefi> <build> default <iso 或 usb>。default 表示原默认模块配置，非可复现开关值。ISO 用 IDE 光驱，USB 为 xHCI + usb-storage。只读启动介质和独立 Virtio 测试盘的 boot / final 两次 QMP 统计均为 0 写字节、0 写操作、0 flush，首次提示符后至 VT 操作结束读取计数不再增长，整盘前后 SHA 相同。每次串口和 PS/2 校验 6 项，原有 hostname、help、VT2/VT1 以及拒绝测试命令和未启用的 disk info 均按预期；画面中 Unknown command 属有意负例。模式间 4 对串口原始字节、12 对 Live 帧像素均相同。结论只覆盖这些脚本执行到回收之前的测试窗口。

## 初轮失败与复核

- parent.log、parent-timezone.log：最初根据 REST UTC 和尾换行还原提交对象不匹配，在写入前拒绝。按原始补丁 +0800 和实际无尾换行的提交正文还原，parent-actual.log 与正式父 SHA、tree 一致。
- negative-first.*：首版 60/61，GNU Make 在准备 shell 命令时吞掉一个尾换行。加入原始值与 strip 对照，保留 repro-newline-diagnostic.log；正式候选 negative-final.* 为 74/74。
- pilot-wrapper.log：试构建本体通过，查看日志的尾命令因工作目录已改变返回 1。保留 pilot.log 和摘要；没有拿它代替正式干净双构建。vm-firmware.log 内的 missing 列表是依赖预检，后续在同一已验签索引内补齐并记录于 vm-dependencies.log、vm-link.log。
- review-evidence-initial.log：二次核查脚本误把开启模式的 PDB 大小当作所有模式大小。更正为实测开关分组；未重建或更改产品。关闭模式同路径的原父与新默认均为 1,036,288 / 1,073,152 字节，开启为 1,011,712 / 1,040,384 字节；符号内容核查独立进行。12 个真实客体无失败重跑。

## 包内只读校验

```sh
sha256sum -c SHA256SUMS
python3 -B harness/product/scripts/review-evidence.py records
python3 -B harness/product/scripts/review-guests.py records
```

Python 3.11+，第二个脚本需要 Pillow。以上只复核记录、图像像素和交叉引用，不重建、不启动虚拟机。records/review-evidence.json 的 original_* 两项来自未脱敏的独立实物复查，不由离线记录重造。records/review-guests.json 为独立审查结果。日志中本地测试路径使用 <test-root> 和 <workspace>，REDACTIONS.json 对照原始及包内文本摘要；PNG 和成品摘要不做任何改写。harness/ 仅供核查当次外置方法，保持相对工作布局的代码，不是主仓工具更新。未打包可执行程序、固件、预取缓存、用户材料或 Git 历史。复建必须取得可信的固定输入、校验摘要，使用隔离的合成盘，并单独确认虚拟机独占和执行范围。
