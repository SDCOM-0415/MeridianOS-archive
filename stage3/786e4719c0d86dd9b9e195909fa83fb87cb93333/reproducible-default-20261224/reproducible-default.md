# 3A：默认模块配置的两路径干净重建

2026-12-24 UTC，独立 Linux x86-64 容器。**7 个指定成品逐一原样比较，7/7 的 `cmp` 返回 0。** 仅验证 [主仓 786e471](https://github.com/KSL-SERVER/MeridianOS/commit/786e4719c0d86dd9b9e195909fa83fb87cb93333)（`786e4719c0d86dd9b9e195909fa83fb87cb93333`）对应源码树。两次均从本地冻结提交 `cc370b6f6f8ff5d26327761b6b0fe315193be331` 检出，树均为 `04be2c8bed5a4b0d21ba279c51b0a70678f59e0c`。不是跨工具链、跨用户或未启用可复现选项的保证。

## 输入与过程

- Debian 13，GNU Make 4.4.1、coreutils 9.7、Clang/LLD 19.1.7、GCC/G++ 14.2.0、Rust 1.85.1、NASM 2.16.03、Python 3.13.5、dosfstools 4.2、mtools 4.0.48、xorriso 1.5.6。两次安装路径、调用名、宿主用户均不变。复核已有固定工具环境 19 项文件摘要；GCC/G++ 另记摘要。
- 以空环境启动仓外驱动，使用相同的私有 HOME、TMPDIR、工具 PATH 和库目录；`umask 077`、`TZ=UTC`、`LC_ALL=C`。两个 0700 临时根的绝对路径长 35 和 52 字节，分时执行 `git clone --no-local --no-tags --single-branch --branch main --depth=2`，源为同一本地冻结库，Git 限本地文件协议。两处核对 HEAD 和树、无工作区改动、无忽略文件、无 build、无共享对象替代路径；313 个跟踪文件的清单一致，构建后逐一核对内容和 Git 状态。
- 仅将 [固定工具提交](https://github.com/SDCOM-0415/MeridianOS-archive/commit/f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da) `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的 11 个已校验文件分别复制到空的 `build/meridian-tools/<工具提交>/`，按 Makefile 的 SHA-256 清单检查原件、各副本及构建后副本。没有下载、安装、复用编译缓存或改写产物。固定时间沿用此前同树默认配置的记录值，不根据本地提交时间重新取值。
- 两次都按 [BUILD.md](https://github.com/KSL-SERVER/MeridianOS/blob/786e4719c0d86dd9b9e195909fa83fb87cb93333/BUILD.md) 的默认模块配置和相对目录 `build`，依次执行：

```sh
nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 tools
nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb
```

| 检出 | 开始检出 | tools | all check iso usb | check |
|---|---|---|---|---|
| A | 18:21:37.529 | 18:21:37.731–37.833 | 18:21:37.886–18:22:11.824 | 5 个宿主测试程序，Ran 23 tests in 0.078s，OK |
| B | 18:22:12.116 | 18:22:12.356–12.459 | 18:22:12.496–18:22:47.568 | 5 个宿主测试程序，Ran 23 tests in 0.115s，OK |

## 结果

- 18:22:47.820–18:22:48.152：每处从 `build` 执行 `sha256sum <七个相对路径>`，逐文件 `cmp A/build/<文件> B/build/<文件>` 并比较两份清单。两份普通/Live PE、两份 PDB、Legacy 镜像、ISO、USB 的完整字节均一致，未过滤时间戳、路径、序列号或调试记录。每组另与[同树前次验收](../ipc-clock-receipt-expiry-20261224/ipc-clock-receipt.md)的本地默认清单比对，七项外加模块配置、Live 布局和测试盘共 10/10 匹配。前次另一组开启时钟查询，不当作同配置重建。
- 两份构建日志有差异：测试耗时、Python 导入目录、xorriso 临时路径和剩余空间不同；宿主文件修改时间也不同。日志、宿主测试程序和中间对象不属于七项。普通 PE 476,160 B；Live PE 1,017,344 B，距 1,031,680 B 上限余 14,336 B。ISO 20,256,768 B；USB 67,108,864 B。
- 18:22:53.041–18:22:55.719：仓外 `nice -n19 python3 -I -B -u verify.py` 只读检查两套成品，检查前后各 7 项摘要不变。用 `llvm-readobj --coff-debug-directory` 和 `llvm-pdbutil dump --summary --modules --files`、`dump --symbols -l` 核实两类 PE 的 COFF 时间均为 0，RSDS 的 GUID 与对应 PDB 相符，Age 1，保留调试信息。普通/Live 各 47 个对象名记录，行映射分别 7,912 / 8,503 条，编译根为 `/MeridianOS`，未发现实际临时根。
- `xorriso -indev <ISO> -report_el_torito plain -pvd_info -find / -type f -exec report_lba --` 配合原始记录复核：`ISO image produced: 9891 sectors`，目录 LBA 33，BIOS / UEFI 项 LBA 34 / 540，加载扇区 4 / 32,768。PVD 创建和修改时间均为 `2026122318252800`；13 个目录记录时间、39 个 Rock Ridge 时间与固定秒数一致。普通 BIOS 镜像等于 MBR、二阶段、普通 PE 加零填充，也与 ISO 内副本一致。
- 每套的 ISO 文件、光盘 BIOS 引导映像、El Torito FAT16、USB BIOS 引导区、USB FAT32 五处 Live PE 逐字节吻合。USB 首分区 LBA 2,048，长度 129,024 扇区。FAT16 / FAT32 的两份分配表各自一致，序列号分别 `6b2c1218` / `1234abcd`；各核对 7 条目录记录的日期与时间字段、1,987 簇载荷链。
- [摘要清单](reproducible-default-sha256.tsv)中 A+B 表示两次相同，仅列一次。未启动系统产物，未运行 QEMU、双链 smoke、USB 启动、真机或压力测试；不能据此关闭阶段 3A。无二进制、打包物、截图或全量日志入档。
