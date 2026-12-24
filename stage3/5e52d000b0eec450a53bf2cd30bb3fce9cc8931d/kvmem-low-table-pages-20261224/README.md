# 3A-1：避免通用内核块耗尽跨区建表所需的低地址页

公开源码：[Meridian OS `5e52d00`](https://github.com/KSL-SERVER/MeridianOS/commit/5e52d000b0eec450a53bf2cd30bb3fce9cc8931d)，父提交 `7c619854466d0f90f49b78396a6ae89c8cf18536`；公开源码与下述本地候选的 Git 树完全相同。精简存档只保留文字、摘要和结论。

2026-12-24 UTC，独立 Debian 13 x86-64 云容器；候选 `aebc6eb4a1c0be6623d9b07506534f88c7cd2ac9`，树 `259b30ea052a749a08999cb5d9d459e0dc130f6a`，本地父 `abbd6f5109b219b77b61fb1df300b671a6035f48`（树 `0f0c4bbe61835d9c7d0d0f16df6931cbf84dfeb9`）。仅覆盖可信单核普通 RAM，不是 S3-MEM 或 3A 整体验收。

## 修复与对照

每跨入一段未占用的 2 MiB 通用窗口，需一张 4 KiB 的低地址叶表。原版把低页优先分给数据，导致分配中途明明还有足够的高页，却缺低页建表。现仅通用块数据在完整恒等映射启用后优先取 4 GiB 及以上的可用 RAM，高页不足时仍可取低页。栈、原始单页、堆、表帧的策略、权限和释放协议均未改变。没有新增外部查询、预留池或压缩迁移。调用方不应依赖数据页的具体物理位置。

同一个仓外调用者复测 `memory.c`、`paging.c` 窗口与原 `kvmem.rs`。下表的低/高均为扣除固定建窗开销及已有块后的空闲页。

| 场景 | 原版实测 | 候选实测 |
|---|---|---|
| 2 低 + 513 高，申请 513 页 | **误拒绝**，先映 512 页再撤销 | 成功，代次 1，正好用尽 |
| 已有 511 页，余 1 低 + 2 高，跨界再要 2 页 | **误拒绝**，先映 1 页再撤销 | 成功，代次 2，正好用尽 |
| 1 低 + 525 高，申请 513 页 | 正确拒绝 | 正确拒绝，仍可重试 512 页 |

两处误拒绝均退出 1，旧块逐页复核不变，退场后恢复 515/515，未丢失代次；不是泄漏。第三项恢复 526/526。测试驱动把预期的旧版失败单列记录，不把旧版算作修好。

## 宿主和构建

- C17 GCC 14.2 `-O2 -fsanitize=undefined -fno-sanitize-recover=all`；纯低页再开 ASan（不含 LSan），4 GiB 附近使用 UBSan 加本进程不覆盖已有映射的匿名 RAM。Rust 1.85.1 `--edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=2`，不声称对 Rust 插桩。只把宿主无法执行的 `invlpg` 换为观察器，调度保护、硬件 A/D 位为模型。逐页检查叶表地址低于 4 GiB、首次映射清零、表与数据计数、撤销顺序；不当作真实硬件 TLB 验证。
- 1,180 次预算测试：固定空窗中，低页至少等于所需表数且总页数足够时才成功。含 513 页数据所需的全部 514 种高低恰足分布及相应少一页、最多 14 张表；616 成功、564 拒绝，成功使用高页 380,419 次、低页回退 185,869 次，失败撤回 340,983 个已映页。另测 513 个交错占用的高页不变、无低页时复用旧表最后一槽、旧主先释放、普通单页和栈仍低址优先，恢复 14,350/14,350。
- 64 轮 4 GiB 临界；纯低页 0–514 可用逐一拒绝，合计撤回 131,840 页，515 页恰足。8,192 步首次适配模型、128 个记录、碎片合并及 8,204 帧逐字清零，恢复 8,396/8,396。另将未改写的物理分配器独立编译链接：映射就绪前拒绝，覆盖 4 GiB 首帧与 16 GiB 末帧、两个保留洞，三轮 8 高 + 4 低、错误归还拒绝及清零，恢复 12/12。
- Clang/LLD 19.1.7、NASM 2.16.03、xorriso 1.5.6。固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 经 Makefile 逐文件校验。缺省配置在新检出重建；六项选配按下表在另一工作副本依次切换，不称六次干净重建。每组通过五个宿主程序、23 项 Python、ISO/USB；核对嵌入普通 PE、校验和、ISO 中三份与 USB 中两份 Live PE。上限固定 1,031,680 B。前期两稿宿主检查和默认/双诊断构建也通过；只对低频的新路径用 cold 提示，物理分配器 COFF 文本 6,155→5,995 B。

| 配置 | 普通 PE / B | Live PE / B | 余量 / B |
|---|---:|---:|---:|
| 默认 | 477,184 | 1,019,904 | 11,776 |
| MBR_CHAIN_DIAG=1 GPT_COPY_DIAG=1 | 477,184 | 1,030,144 | 1,536 |
| RAMFS_PAGES=1 RAMFS_TIMES=1 | 482,816 | 1,031,168 | 512 |
| EXT4_DIR_DIAG=1 LIVE_RESOURCES=1 EXT4_RSC_CHECK=1 | 477,184 | 1,030,144 | 1,536 |
| LIVE_RESOURCES=1 CONFIG_LANGUAGE=1 RAMFS_PAGES=1 | 481,280 | 1,028,608 | 3,072 |
| MEM_PRESSURE_EVENTS=1 | 479,232 | 1,024,000 | 7,680 |
| PTY_TTY_QUERY=1 PTY_INPUT_READY=1 PTY_LINE_CLEAR=1 | 477,696 | 1,020,928 | 10,752 |

仓外夹具不写入产品。主要命令（以固定工具环境、独立目录为准）：

```sh
nice -n19 bash harness/run.sh before01
nice -n19 bash harness/run.sh approved01
nice -n19 bash harness/extra.sh approved01 final01
nice -n19 bash harness/domain.sh domain01
nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 tools
nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [表中选项] all check iso usb
nice -n19 make --no-print-directory -j1 -f Makefile -f ../harness/probe.mk VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 tools all iso
nice -n19 bash harness/live-env.sh check
```

默认 ISO SHA256 `3d98e222bffe34cae75e1d9f08048ea2b744e773b8751095babcc779a545a993`，USB `d900bb20c5e7a0ac748a7ef205265f63c9642f2aa6c889b53d6230d3755c3ae4`。外置调用者 ISO `ce93b1e890822a788af4796fbce29019faaa54f0dbe8adad7f92d9373cc44a88`，仅 78 个通用目标中的 main.c.obj 不同；Live 的 storage/install 也相同。

## QEMU：4/4 只读 Live ISO 实测

独占窗口 15:07:17–15:07:49 UTC；仓外 `nice -n19 bash harness/live-env.sh run`。Q35、TCG、1 线程、256 MiB、禁网，ISO 与 2 MiB 合成测试盘只读；OVMF 用专用变量副本。下表记录由冷启动至 TTY 复测的区间，未重试。原样不改内存布局。仅外置调用者设置 `max-ram-below-4g=192M`，检验固件实际交接的高低页，不改写固件内存图。

| 镜像 / 固件 | UTC | TICKS | 调用者前→后空闲页 |
|---|---|---:|---|
| 原样 SeaBIOS | 15:07:17–21 | 36→261 | 无外置调用 |
| 原样 OVMF | 15:07:21–28 | 38→263 | 无外置调用 |
| 外置 SeaBIOS | 15:07:28–35 | 123→371 | 47,603 低 + 16,384 高，63,987→63,987 |
| 外置 OVMF | 15:07:35–49 | 81→326 | 35,548 低 + 16,384 高，51,932→51,932 |

两个外置调用者用普通取还页接口控制空闲分布，串口均按序出现：

```text
KVMIX 1+514 reject 513 PASS
KVMIX 2+513 exact 513 PASS
KVMIX 511+0+3 reject 2 PASS
KVMIX 511+1+2 exact 2 PASS
```

前两项均有 515 个空闲页，但只有第二项有两张表所需的低页。后两项旧块占 511 页，余 3 页；跨界再要 2 个数据页，零低页时失败不动旧内容，有 1 个低页时成功。逐数据页验证首尾字清零与读写；先释放旧 511 页，剩余 2 页仍可读，再释放最后一块。低地址表帧在宿主 HAL 观察器逐项核对；客机只验资源分布和实际效果，不读取或改写页表。

均通过 PS/2 与串口输入、Ctrl+C、VT1/VT2 切换恢复；四张实抓 PNG 本地逐张复核，VBE 1024×768、GOP 1280×800 可见返回 TTY1 后的线程列表、递增 tick 和提示符，不把终端图当作分配器证据。QMP 记录首次提示符至结束读量不增；ISO 和测试盘全程累计写入、flush 为 0，前后摘要不变，合成盘 SHA256 `df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597`。预期只读盘提示不当作写入能力。宿主终止客机后进程数为 0，复取并释放锁。本轮未做 make smoke、USB 实启、真机、多核、运行时大页拆合、用户空间或磁盘样本执行验证。

完整日志仅留 SHA256 和结论，见 [记录](checks.tsv)。无二进制、原始帧或打包文件。
