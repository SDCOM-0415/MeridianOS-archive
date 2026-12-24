# 3A-3：FAT32 空旧簇链不再重复刷盘

主仓 `e08055696f1f66c79880fa7f99dd2931fc0a74d0`，测试树 `a7070669782eb600b264a13675dabd1aa7997713`；对照 `61e62e1e71dfdebbaf285ef56bc8e55ed96a8deb`。只在 `fat32.rs` 的内部释放步骤对两个槽均为 0 提前返回。两处调用者在此之前均已成功写并刷目录。新数据与双 FAT 写后的刷盘、目录写后的刷盘和真实旧簇回收后的刷盘均保留；任何实际回调报错仍沿原路径停止，不制作成功结果或承诺自动恢复。没有引入缓存、挂载方式或文件系统新能力。

## 宿主配对

仓外内存扇区夹具用产品 FAT32 源，固定 Rust 1.85.1。依次用 `--edition=2021 --crate-type=rlib -D warnings -C panic=abort -C opt-level=2 -C no-vectorize-loops -C no-vectorize-slp` 编译 provider；仓外测试器以 `-C opt-level=1 -C overflow-checks=yes` 分别运行对照和候选。不存在、空、一簇、两簇普通文件；`:wq` 对照 0/1/512/513/1024 B，另有普通 `write` 与跨目录 `mv`。每成功用例重新挂载内存卷核对内容或移动结果及独立草稿。各 27 个成功用例、66 个实际写入后的 flush 失败位置，均停止卷、清理相关编辑状态，不报告成功。旧版另外有 16 个无待写的尾 flush 可使卷停用，候选未再发出这些请求。去除无待写的 flush 后，两版全部读写与有效 flush 顺序逐项及摘要相同。

固定工具档案 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。两套干净 `nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb` 均通过。默认 Live 1,019,904 B，余 11,776 B；同时启用 `RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1` 时 1,031,680 B，余 0 B。紧布局只构建、未运行。仓外 QEMU 门控的首次纯静态预检拒绝了固件目录中预期的 SeaBIOS 符号链接，未开客机；复核后仅固定允许两个已知链接指向已校验的官方工具副本，测试用 ISO 和 DATA 仍必须是非链接普通文件。

## 默认 Live 双固件，保存后冷读

2026-12-24 19:28:48–19:29:06 UTC。Q35 TCG 单核 256 MiB，无网、非 KVM、无真实硬盘，候选 Live ISO 只读为唯一启动项；每个固件使用同一合成 64 MiB 无引导普通 DATA 母盘的独立私有副本。SeaBIOS 保存和冷读完成后才开始 OVMF 两台；共 4 台，首轮 4/4，正常关机无残留。每次启动先确认 RAMFS；逐页核对内建磁盘菜单，仅进入 vd0 → vd0p1 → Mount，再退出菜单。启动和挂载过程均 0 写、0 flush。

- 保存仅 `write A.TXT fresh`；每次保存 4×512 B 写和 2 次 flush（QMP），光盘零写/零 flush；四个变化扇区为 2080、3104（两份 FAT）、4128（目录）、4131（文件）。其他扇区逐字节不变，双 FAT 一致，原有 GOOD/TEST 文件和引导、保留区不变。宿主事件序列单独核对每个实际刷盘位置。
- 每固件以全新 QEMU 进程读回同一副本，仅读 `cat GOOD.TXT`、`cat A.TXT`；新文件为 `fresh` 加换行，6 B；目标盘零写零 flush，冷读前后全盘 SHA-256 一致。两个固件盘逐字相同。两个实际冷读画面已目检，仅公布摘要。
- 独立固定 mtools 的 `mtype -i 临时盘@@1048576 ::/A.TXT` 得相同 6 B；只读分区切片 `fsck.fat -n` 两份均为 3 文件、4/124896 簇，返回 0，前后切片摘要不变；报告空闲簇摘要未初始化，与母盘已有状态一致，未修复或改变 FSInfo。

不替代缓存、卸载、崩溃/断电原子性、安装盘启动、USB、真机或全阶段验收。全量日志与临时产物不入库，仅留 [摘要](fat32-empty-chain.tsv)。
