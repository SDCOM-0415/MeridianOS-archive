# Meridian OS 3A · 分离链接路径和介质日期的宿主复核

2026-12-24 UTC，x86-64 Debian 13 定制容器。仅宿主，**没有运行 QEMU、未验证启动**；没有修改主仓、源码、出厂 PE、PDB 或镜像。此处是固定父树的实验，并非合入或整项验收。

- 主仓 [f93781b30445c609c0c19268be6288d7e54acfdb](https://github.com/KSL-SERVER/MeridianOS/commit/f93781b30445c609c0c19268be6288d7e54acfdb)，Git 树 31f5a6304759f9f12d8f9161d68bef14a589488a。GitHub codeload 的 PAX 注释为该提交；完整暂存后复核 Git tree，对临时目录执行 checkout-index，核查每个文件的 Git blob/模式和新增文件，构建前后再核。全部源文件的归档时间与提交时间对应，1798050328（2026-12-23 18:25:28 UTC）。VERSION=dev、LC_ALL=C、TZ=UTC。
- 存档仓 [268a37e](https://github.com/SDCOM-0415/MeridianOS-archive/commit/268a37e0a5b6bb5b25817a6ccddaa479f17b6931) 对应本树的 disk-info-validation.tar.gz，整包与其中 tools/verify-media.sh 分别核对 SHA-256；外部工具只用主 Makefile 指定的 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da，GitHub raw 直取，11 项分别先验 SHA 再用 make tools 复核。
- 历史日志可核 Debian Clang/LLD 19.1.7、NASM 2.16.03、rustc 1.85.1、mkfs.fat 4.2、xorriso 1.5.6；此前 mtools 上游版本记录为 4.0.48，所取上批包内日志未独立打印它。本轮 Debian 13.8 签名索引（2026-11-21，sqv 验证）锁定当前包：Clang/LLD/LLVM 1:19.1.7-3+b1、NASM 2.16.03-1、mtools 4.0.48-1、dosfstools 4.2-1.2、xorriso 1.5.6-1.2+b1。Rust 官方 1.85.1 发布清单和组件逐个校验，含 x86_64-unknown-uefi。具体 URL/包 SHA 在 records/pins*.log、pins/*.json；安装包仅解包到私有工作目录，不宣称等同上批二进制。
- 只对原始字节用 cmp 和 SHA-256；没有将“归一后摘要”冒充逐字节结果。日志中试验本机根路径以占位符代替，原始日志哈希、二进制成品哈希和比较数据保留，脱敏后的文本以本包 SHA256SUMS 为准。见 REDACTIONS.json 的原始日志与脱敏日志对应关系。未打包工具缓存、原始二进制、私有工作区或 Git 元数据。

## 1. 链接与路径（15 次独立干净构建、10 组对照）

- 原配方同目录分时五个文件相同；同样 BUILD=build 换目录，普通 PE/Live PE/Legacy 相差 8/20/8 字节。Live 的 20 字节为内嵌普通 CodeView GUID 中 8 字节、其 POSIX cksum 4 字节和外层 GUID 中 8 字节；不同路径的具体字节差数不是常量。两种 PE 均实查调试目录和对应 PDB 的 GUID、Age、类型、非剥离状态，核对 Live 全部五个内嵌校验和、Legacy 整盘及嵌入。
- 仅设编译目录、仅设链接源目录、两者同时设置（仅 -fdebug-compilation-dir）均仍不同。直接 -object-file-name=... 虽字节相同，却令 S_OBJNAME 空，弃用。最终控制为 Clang/Clang++ 开 -ffile-compilation-dir=/MeridianOS，C/C++ 对象另传 -Xclang -object-file-name=/MeridianOS/$@，lld-link 另传 /pdbsourcepath:/MeridianOS。保持真实相对 BUILD=build、同一工具安装路径、相同对象序列和链接参数。
- fixed-a、fixed-a2、fixed-longer-root 同目录分时及异目录共三次，普通 PE/PDB、Live PE/PDB、Legacy 整盘原始字节相同。普通 570 个过程名、7,836 条行映射；Live 580 个过程名、8,427 条行映射；两者各 47 条 S_OBJNAME；与原版名称、源校验、行表、分类计数对照。普通 477,696 B；Live 1,020,928 B，与原有 1,031,680 B 上限相差 10,752 B。
- 负例：将 BUILD 名换成 output 后再次不同。50 个中间 COFF 对象的时间戳可变，不承诺中间对象。Clang CodeView 命令保留实际工具路径，**不承诺跨工具路径、版本、不同编译参数或其他宿主**。原始对照在 records/first-differences.log、records/inspect-stage1.log、records/stage1-comparisons.json，每次的调用、操作数、PDB 日志、原始 SHA 在同名子目录。

## 2. 同一 Live 的分层封装（12 对介质、8 组对照）

每组复制已核准确摘要的同一份普通 Legacy、Live PE 及其 BIOS 布局输入。make -o 只固定这三件上游依赖，在全新目录重新执行 iso usb 规则；外置实验按记录通过 make -f - 将原配方只变动一两行，没有改原文件。检查前后输入字节与纳秒时间不变，成品生效后只读验证。用历史 verify-media.sh 逐次提取 5 处实际 Live、两卷 fsck.fat -n，再独立解析 PVD、El Torito 双启动校验、boot-info-table、MBR、FAT 双副本/簇链和 EFI 实物，核对 ISO 内 Legacy 文件。

| 配方 | 跨构建 ISO / USB / FAT16 / FAT32 差异字节 | 判断 |
| --- | --- | --- |
| 原配方 A → B | 75 / 14 / 18 / 14 | FAT16 4 字节卷号和 14 字节目录时间，FAT32 14 字节目录时间；ISO 除 FAT16 外还有 57 字节日期 |
| 仅 SOURCE_DATE_EPOCH | 49 / 0 / 0 / 0 | ISO 文件记录日期仍变 |
| epoch + FAT16 --invariant | 98 / 0 / 0 / 0 | 仍是 ISO 日期；两卷号还都变作 1234-ABCD |
| 显式规范 xorriso 时间、所有者和 FAT16 invariant | 0 / 0 / 0 / 0 | 较多参数，不选 |
| epoch + 仅 xorriso --set_all_file_dates | 0 / 0 / 0 / 0 | 选用；同路径分时和不同路径三份均相同 |

最少改动的实验值：环境 SOURCE_DATE_EPOCH=1798050328、TZ=UTC、LC_ALL=C，xorriso -as mkisofs 以 UTC 时间串 --set_all_file_dates 2026122318252800 构建。FAT16 卷号 6B2C-1218 来自本次 epoch，USB 仍为原有 1234-ABCD。仅验证同用户/umask 的构建，不保证跨 UID/GID。记录在 records/media/structural-first.log、comparisons.json、各组 record.json、structure.json、external.diff 与 cmp-* 中。每个 *.cmp 是 cmp -l 实际输出：十进制一基偏移、两列八进制字节，空文件搭配返回码 0 表示相同。

## 选定实验产物（原始 SHA-256）

| 文件 | 字节 | SHA-256 |
| --- | ---: | --- |
| 普通 PE | 477696 | d552248cbb66c58095c3ad72351e4e748a5b14d777c08ce00e30f1105b5cca20 |
| 普通 PDB | 1011712 | a7a021b764b812a1be878849553e6f92bf1e55d0a583db79699386911314e2c3 |
| Live PE | 1020928 | 566c474936671cc629c5856811b6d109deb8c13a6e938b9ad1649f593d0fc752 |
| Live PDB | 1040384 | 6242556cb504c5c0f59eabf6be04c0ab3766d80f26652443cd2863489b7489e5 |
| Legacy | 1048576 | 6289f50aea19dbc3772ae53bb210cec2afca720aadf0acc87572b79772db235f |
| ISO | 20264960 | 6d069eb6507c87e4c191e20829261087998dc2ddc75512fdf07d35bc9409aaf3 |
| USB | 67108864 | e66fef99552b7be968d04919e1dac2eb7fc1d100660bbdee87e2e11e857b11f6 |
| FAT16 | 16777216 | 433286f54d0727d31b8201e91aee89420db6221465d355f3e633a0b48b88aedc |
| FAT32 | 66060288 | 0e401100f0ccba0193a84cc9b50011d1130f85be015781aba8df5fddf566a219 |

## 复检方法

1. 在新目录中复制 harness 至 scripts，按 records/environment.log 的固定 URL 与 SHA 获取 inputs/main.tar.gz 和 inputs/disk-info-validation.tar.gz。验证前者 PAX 注释及全树时间，解包为 inputs/source/MeridianOS-<完整 SHA>，原地 git init、git -c core.autocrlf=false add --all --force .、git write-tree，须与上述 tree 一致。只解包后者的 ./tools/verify-media.sh 至 inputs/verify-media.sh 并核对包内 SHA256SUMS，脚本校验值已写在 media.py。
2. 使用 Debian trixie InRelease、main/binary-amd64/Packages.xz 和官方 channel-rust-1.85.1.toml（SHA 见 records/environment.log），先验证 Debian 签名和签名内索引摘要、Rust 官方清单摘要。把清单放进 inputs/debian、inputs/rust；read-index.py 与 read-media-index.py 产生 pins 对应文件后先与本包对照。get-pins.py 和 get-media.py 仅预取固定源、校验与本地解包，构建阶段无网络依赖。
3. 建空目录 checkout、runs、evidence、media-roots、media-runs、media-tmp、evidence/media。source scripts/media-env.sh。逐组按 records/<组名>/run.json 的 argv 和 cwd 末段使用 run.py（NAME LOC BUILD '编译器增量' '链接器增量'），实例如下；inspect-stage1.py 核所有组。media.py 接收 NAME LOC VARIANT，对应 records/media/<组名>/record.json，inspect-media.py 核完整矩阵。重跑负对照要跨实际 FAT 时间粒度，差异字节数以本次真值为准。

    python3 -B scripts/run.py stock-a1 a
    python3 -B scripts/run.py fixed-a a build '-ffile-compilation-dir=/MeridianOS $(if $(filter %.S.obj,$@),,-Xclang -object-file-name=/MeridianOS/$@)' '/pdbsourcepath:/MeridianOS'
    python3 -B scripts/media.py minimal-a a minimal

4. media.py 用本次选定输入的原始 SHA 做强约束。不同安装路径使原始 PDB/PE 摘要变化时，不得把新输入冒充上述字节；先独立核新建三组原始输入是否相同，再以新独立摘要作为另一批实验的固定输入。此证据包不含可执行镜像、构建缓存或新的官方测试代码。
