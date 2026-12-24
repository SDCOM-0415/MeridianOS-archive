# 3A-3 · 可选 Live FAT32 资料目录只读展示

2026-12-24 UTC，x86-64 Linux 云端容器。独立验收源 1a29a0d903aca5dc4604abe851acc11aa2a70a76，tree 856547897f873e710e561e5383fdc50f440676fd，父基线 f6f16f88c393977d252722992732ccf79e0b27bb（与评审 fe111433e223b9bf8f5628bba4779a248619f771 同树）。此记录对应独立树；不据此声明运行了集成树或默认集成镜像。

## 构建与宿主

- 两次干净检出，分别使用默认和 FAT32_DIR_DIAG=1。固定脚本 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da 缓存经 make tools 校验。Clang 19.1.7、Rust 1.85.1、GCC 14.2、dosfstools 4.2。命令：nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [FAT32_DIR_DIAG=1] all check iso。两者宿主测试、23 项 Python 测试和双引导目录通过；Python 桩测试不是实际启动。
- 默认 Live 1,018,880 B，距 1,031,680 B 上限余 12,800 B，PE SHA256 38e5c7118ecf5aa44e0ffd3c670bacb6c417fecd10abe3d0780b56e042fd2da6，ISO SHA256 910793f05d8f83e8b27d84dd761031f0192d6d6b84f3b86ceaeec6f8f7bdc67b。
- 开启 Live 1,029,120 B，距 1,031,680 B 上限余 2,560 B，PE SHA256 432a530f27f5ffddc0957634d9a538e1613ae6420a00b5ac4abe939d03214afb，ISO SHA256 605c7596bba36c889461d287fbca43ebcfe829db2cfb8eabc5a14700922f3b4f。
- 两份普通 PE 和 Legacy 镜像逐字节相同，均不包含新命令；默认 Live 无此命令。-n 检查无效开关或禁用工具/FAT32 组合均按预期拒绝；其他功能组合只做构建计划检查。
- 首轮简繁帮助字形检查发现“卷”“八”缺失，改用“目录/目錄”和数字 8，重新对照现有 504 字形零缺失。文档锚点及 git diff --check 通过。
- 隔离文件盘：128 MiB GPT、LBA 2048 起 126976 个扇区的 Basic Data 分区，mkfs.fat --invariant -F 32 -S 512 -s 1 -i 1234ABCD -n PUBLIC -h 2048，mcopy/mmd 添加 4 个公开测试文件和 1 个目录；mdir、fsck.fat -n 通过。整盘 SHA256 4513f4841bab97c49e9edc56ff14a7509778f468829e7b9b62db6d39ddf7a7f3。
- 宿主 C 调用产品 Shell 辅助函数和产品 Rust 解析器，存储调用替换为只读测试视图。rustc --edition=2021 --crate-type=lib --emit=obj -C panic=abort -C opt-level=2；gcc -std=c17 -O1 -fsanitize=address,undefined -fno-omit-frame-pointer -no-pie。首轮 LeakSanitizer 在 ptrace 下无法运行，退出失败；仅关闭泄漏检查后 ASan/UBSan 的 C 边界测试通过，Rust 未做 sanitizer 插桩。
- 213 次终端结果对照通过：195 种长名长度、UTF-16 代理对跨记录、0/16 项、旧短名、错误标识、参数、I/O 失败及格式不支持。全程仅提供引导记录、两份 FAT 元数据和一个目录扇区；UTF-8 快照重排不再读盘。

## 双启动链 · 实际 QEMU TCG

2026-12-24 11:12:50–11:14:13 UTC，四台逐一运行，无重试。qemu-system-x86_64 -machine q35,accel=tcg -m 256M -smp 1 -nic none -display none；ISO 只读，传统 Virtio 挂每次新复制的合成 GPT 文件盘。串口依次核对 help disk、主机名、参数、双标识、精确文件/目录文本和 pwd。启用构建另查简繁帮助、错误序列号和不存在的分区；默认构建确认命令不存在。QMP 核实 KVM 未开启并采集磁盘统计；宿主另比对首尾 SHA256。启用版实看 SeaBIOS 1024×768 及 OVMF 1280×800 屏幕，简繁帮助和目录均可辨，图片不入本批。

- on bios: PASS；TTY 就绪后读测试盘增加 223744 B；介质和测试盘写操作/写字节/flush 全为 0，首尾摘要一致。
- on uefi: PASS；TTY 就绪后读测试盘增加 223744 B；介质和测试盘写操作/写字节/flush 全为 0，首尾摘要一致。
- off bios: PASS；TTY 就绪后读测试盘增加 0 B；介质和测试盘写操作/写字节/flush 全为 0，首尾摘要一致。
- off uefi: PASS；TTY 就绪后读测试盘增加 0 B；介质和测试盘写操作/写字节/flush 全为 0，首尾摘要一致。

关键串口摘录：

~~~text
disk fat32-dir d4c3b2a1-f6e5-4231-98ba-dcfefdfcfbfa 1234abcd
fat32-dir: read-only entries=5
file LEGACY.TXT
file PUBLIC~1.TXT LFN="Public Notice.txt"
file __SAMP~1.TXT LFN="\xE8\xB5\x84\xE6\x96\x99 Sample.txt"
file MIXEDC~1.TXT LFN="MixedCase.txt"
dir  PUBLIC~1 LFN="Public Folder"
disk fat32-dir d4c3b2a1-f6e5-4231-98ba-dcfefdfcfbfa 1234abce
fat32-dir: rejected, status -3
~~~

未放宽 DATA、VFS、挂载、身份检查或写入权限；只列资料卷首层、同一 512 B 目录扇区。没有跨扇区 LFN、长名路径查找或创建、真实硬盘、真机、任意外部卷兼容或阶段关闭结论。

## 原始日志 SHA256

完整日志留摘要，不上传原日志、磁盘、镜像、打包件或截图。

~~~text
9559807be3826f7ace948dcf6eb922acae3d7ac031008611f43054f0d7351367  baseline.log
609149c7a5c8a77bee4e947fbb901523ef093faff6168073c0ca35249c1fc72e  diag-build-1.log
4453d6b511cbfa8cc23e77d08543e7c0695e92a66c5d310a17aac5f7313ed8fd  clean.log
172fc38e1f500e16e37ce0221a440117533236e1c79b0ce3ba35245aa6030d44  off.log
18c3e5d7268caba3151f7666f90dc1acc24c4357f7b53e892a7f671ccb908c17  glyph.log
3c982064ea616468a62b0909f8563a6fab19f871c43d9400f76a09fda7a782a2  clean-glyph.log
facf1b4db9084e6d03f0d73066d6fb0872bf69cccf4d1ed088f8a4e05fdaf491  off-glyph.log
8cd40418c6fb0b2b2f7999b46e0a005aeec0ee3d74810171b206a8aff23dd6fa  fixture.log
1f892913a9e6dab35d5de74fe74fe15a910abc4fe9c872ecc6fca22b59e766a0  host-1.log
5d8ec43f05e0895f96312075e986ca3f2836164f808c67c59a6938ea59a160d6  host-2.log
5d8ec43f05e0895f96312075e986ca3f2836164f808c67c59a6938ea59a160d6  host-final.log
f0a2d3709020a267d0814b4a2a4bac773451adab3a0cc4a7ab2cf91ef7a49511  preflight.log
af4b4e657158cf57e37233bafee06568b719aeae549ec949460741fa3f4703c3  combined-plan.log
bc71e8156a78210cc6bfec91d550194b23af5ecc554ff78f403fc0731a6f9cd8  fresh-on.log
7dbf933d4eafd3a89ac408920d0d06a3c6db9f095646b58ecf0ad9b5f592a664  fresh-off.log
377c19764958702a150fd8945eb2fe5d532319b978d23d4f2f5ce99ea63701e4  fresh-build.log
5ba4d4e0057445d7521a69b795cc6ed03342ea37f465b8ce371b6ecac027b1c3  guest-1.log
67a70adfb786cfbf359307eb26a21f277d146a4dacb403fd0507eb1bfd3555b9  vm-off-bios-1/kernel.log
6581870cdea23ca464ec5a59526e43928a405bd16ac7894828f10e80143d534a  vm-off-bios-1/qmp.log
2f623249bb66f010638fe2906625fc2931fdab43ea45591ecae72c1f5c2b8406  vm-off-bios-1/serial.log
e89201077ada6b3d2d6a1b606bd14d5e0fe8d29933c68fe37d59ac7531cf75f2  vm-off-bios-1/stderr.log
609b51232c5c5d61057930d893044bbf7d42a0715b71a80eb43ec6b14fb281c5  vm-off-uefi-1/kernel.log
6934355314b56f9672823c04cf1c047045192f5c1e39b87af5081fe3f9351643  vm-off-uefi-1/qmp.log
15b82a832fac434f643d29d1ac1aff47bb0e5befa89c5e1b4ae295038fe4d1ce  vm-off-uefi-1/serial.log
e89201077ada6b3d2d6a1b606bd14d5e0fe8d29933c68fe37d59ac7531cf75f2  vm-off-uefi-1/stderr.log
67a70adfb786cfbf359307eb26a21f277d146a4dacb403fd0507eb1bfd3555b9  vm-on-bios-1/kernel.log
fc7c724f605761fbcd27d9ae670b6bd923741b2d7b8cb3eac820beb1ff1f09f7  vm-on-bios-1/qmp.log
363c66a33ecf2cf476b4ef13e58a75d3494bab0f9b2d9240aacd0900927e368b  vm-on-bios-1/serial.log
e89201077ada6b3d2d6a1b606bd14d5e0fe8d29933c68fe37d59ac7531cf75f2  vm-on-bios-1/stderr.log
609b51232c5c5d61057930d893044bbf7d42a0715b71a80eb43ec6b14fb281c5  vm-on-uefi-1/kernel.log
6105712eef2e175a089a50bce08c4e1d876241f2dfbf7f958c83135572c9dc1f  vm-on-uefi-1/qmp.log
47655eb4047a5279a008a1abe9f2e210c3dbc0318e5b42cb27a30fad724bbef4  vm-on-uefi-1/serial.log
e89201077ada6b3d2d6a1b606bd14d5e0fe8d29933c68fe37d59ac7531cf75f2  vm-on-uefi-1/stderr.log
6d618d404e30c6e67eff2fa1908bfec36d944b412bdb895a4d0d650b28a2e6dd  vm-off-bios-1/result.json
4645bbc73439fab9d71fc4e1598cef763e2cbeb6a0d77099f4bb71c8fea27b61  vm-off-uefi-1/result.json
c351cbea35a15233b0e37290db2e9978b289bcddc27c5959ac50f54c241582a9  vm-on-bios-1/result.json
6ca699681df563fdd53f24e65c7e82ea73108e1d5e2aa7e887ac547f7129b666  vm-on-uefi-1/result.json
~~~
