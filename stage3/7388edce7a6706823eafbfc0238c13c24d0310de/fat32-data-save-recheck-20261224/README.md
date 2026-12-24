# 3A-3 S3-VFS：已装 FAT32 DATA 的普通文件发布前复核

2026-12-24 UTC；主仓 7388edce7a6706823eafbfc0238c13c24d0310de，树 df9f06951d46485839e46053b8f3dd0f6c058ed9。受验树为本地 30db3964435f119dc4cd7483f85d2cf78adbfa50，基线 8b894f33f4a9074215639fa144002f4c30671ea0（本地 254f2bcd068bd0d0fcd5164268d671d1b1cca141 同树 03972f37f9a419011fd551c00e5daa18841e4042）。只变更 `src/kernel/fat32.rs` 与 `docs/bringup.md`。环境：独立 x86-64 Linux 6.18.64 容器；SHA-256 见 checks.tsv。

**结果：普通文件保存与独立冷启回读通过；首次传统接口引导和第二轮 UEFI 全程零刷新断言均失败，详见下文。**

**范围。** 本次实际保存开始时重查唯一可见短名、父目录、槽位、类型、起始簇及长度；新建要求同名不存在、有空槽。数据、双 FAT 和既有刷新之后，提交前复读父目录整扇区，不一致或读错停用卷，不再写目录或释放旧链，每次最多两个未发布暂存簇。不保证已提交的写/刷盘报错后能回滚，不修盘、不保证掉电原子性或热插拔，不校验文件正文是否被外部替换。无证据说明普通用户曾丢档。另一终端在保存前合法修改邻项仍有效。不是权限或卷身份授权，没有新增可写 VFS 路由、Unix 根、长名写入或多簇目录；不勾选里程碑。

## 宿主与构建

- 外置内存后端，rustc 1.85.1 --edition=2021 -D warnings -C panic=abort，真实 FAT32 rlib opt-level=2，夹具 opt-level=1 / overflow-checks=yes。bash tests/check.sh host01：0..1024 字节逐长度走旧文件、首个 E5、00 末尾三种槽，共 3,075 次保存并重挂，覆盖双终端同名忙、邻项先保存，满目录保稿重试和子目录。85 次写前矛盾、7,680 次末复核差异（3 种槽 × 0/1/512/513/1024 B 五种长度 × 512 个位置）、250 次回调错误（含写后报错）全过；只对新增保护做故障模拟，不是客机故障试验。
- bash tests/equivalent.sh equiv02 对照原树：306 种目录、4,896 次规范短名查找、卷标/E5/00/满槽，末槽子目录、600 B 双簇普通文件与读错、只读 LFN 1,172 例。两端各 326 行、598,796 B，逐字一致。可写目录本只准一个 512 B 簇，不声称跨扇区目录。
- 固定工具 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da，缓存 11 项逐一匹配。干净构建以 nice -n19 make -j1 --no-print-directory VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 为前缀，默认 tools all check iso 后 usb；其余均 `tools 开关=1 build/live/bios-kernel.inc`，仅布局、未启动。默认 PE 476,160 B，BIOS Live 限 1,031,680 B；USB 校验 LBA 33 起的 Live 和实际 FAT 内 Live，非 USB 启动。未改编译选项、上限与默认功能。

|开关|Live B|余量 B|
|---|---:|---:|
|默认|1,017,344|14,336|
|SCHED_TTY_BUDGET|1,017,856|13,824|
|RAMFS_PAGES + RAMFS_TIMES|1,028,096|3,584|
|上行 + SCHED_TTY_BUDGET|1,029,120|2,560|
|RAMFS_WATCH_SHELL + RAMFS_MULTI_WATCH|1,025,536|6,144|
|上行 + RAMFS_SHELL_COMMIT|1,027,584|4,096|
|上行 + SCHED_TTY_BUDGET|1,028,096|3,584|
|SCHED_TTY_BUDGET + VFS_EXT4_DATA|1,021,952|9,728|

**保留负结果。** 首版本地 b7790a0c8b574ddd1fa60b589ceae0e3760e2c6f，树 32fe7077dd36539cb51766fb602d0b08166d6933。host01 缺夹具 BPB 媒体字节，挂载断言失败；只补 0xf8 后 host02 通过。build01 默认可建，建立下一配置的嵌套共享检出失败；改为独立工作树后 build02 的 USB 通过，但默认 Live 1,022,464 B，PAGES+TIMES 及再加调度分别 1,033,216 / 1,034,240 B，被原限制拒绝（PE exceeds the BIOS payload limit），此版丢弃。改为合并目录扫描和定长短名比较，obj01/02/03 检查同一 UEFI 对象 .text 34,297 / 32,527 / 32,547 B（上游 33,880，首版 35,099），最后一版重跑全部宿主与上述布局。equiv01 夹具未使用 get，在 -D warnings 下拒绝；加回 600 B 读回断言后 equiv02 通过。

## 客机方法与首轮失败

- 受验产品未插桩。独占锁内 Q35，TCG，1 vCPU，256 MiB，-nic none，无 KVM、无宿主块设备。只读 ISO 仅安装时作为第一启动介质，硬盘回读各起全新进程且无 ISO；SeaBIOS 和 OVMF（只读 CODE、每次新建临时 VARS）各自独立。前两轮每种实际安装的固件一张全新、私有、标记于 LBA 34 的 128 MiB 稀疏合成盘；不挂载。每台启动前核对 313 项文件清单、ISO/固件、设备文件身份及磁盘 SHA，-S 暂停后经 QMP 再核实际介质和读写属性。首错即停，不自动重试。
- 四次 --preflight（static01/02/03/04；只检查不启动）。首轮 bash tests/guest.sh --run 以传统 Virtio 参数 disable-modern=on,disable-legacy=off,queue-size=128,vectors=0，BIOS 安装通过，991 次各 512 B、2 flush；第 2 台 QMP 恢复后 150 秒未见 TTY1 提示，COM1/2 均空，未送命令无截图，主程序失败退出，QEMU 经正常终止回收。该台仅有启动前计数，trace 无写事件，**不称末次 flush 为零**。未开其余四台。锁内只读复核，整盘、主备 BPB、DATA 未变，MBR 代码 440 B、LBA 1..32 的 stage2、4131..5060 的 476,160 B PE 逐字匹配。该设备参数不同于 docs/bringup.md 的单 Virtio 双接口方案；不能据此确定固件根因或产品回归。
- 第二轮 bash tests-v2/guest.sh --run 使用手册双接口参数 disable-modern=off,disable-legacy=off,vectors=0，不指定队列。BIOS 重装的整盘摘要与上轮相同，三台验证全过。UEFI 安装通过，随后首次单盘启动出现 TTY1。QMP 从启动前 0/0 到首提示读取 744,960 B、0 写、**6 flush**，违反原定 0 flush，守卫失败退出。尚未发任何命令，未开后续冷启，原盘 SHA 不变。失败前仅设等不到提示符才留屏，故没有本次失败的画面。
- 历史 35fc243c 对应存档 47e3f716b5b1cdf9a85536ce4bbda40cc1188277，Virtio 双接口冷启记录有盘摘要，未给出可比的 QMP flush 基线（且 PCI 插槽不同）。既有 SATA 数字不可外推。只称这六次出现在启动至初始提示符之间，不归因于固件，也不把旧断言改作通过。
- 第三轮 bash tests-v3/guest.sh --run 只复用第二轮刚建立、未开始保存的唯一 128 MiB UEFI 合成盘；核对同一 inode、所有者、单链接、标记、SHA 和 PE、分区、空 DATA，移除安装及 ISO 入口。两次新进程、各自全新 VARS。预先冻结严格的分段判据：QMP 从暂停的 0/0 到首次提示符必须恰好 0 写/6 flush，立刻暂停重检累计与整盘 SHA 后才继续，按每步绝对累计核对。保存阶段增量 23/12，冷启提示符后增量 0/0，不接受其他读写边界。

## 双固件实际记录

每个计数均为 **目标盘写次数/flush 次数**，不是 VARS。虚拟块写每次 512 B，QMP query-blockstats 的操作数及字节数与 virtio_blk_handle_write 的逐 LBA 顺序核对。表列每台从初始暂停至末次暂停的绝对累计，以及首个 TTY 提示后增量。仅列最终有效链路的六台，不抹去前两轮失败。

|轮次与固件|用途|首提示|最终累计|提示后增量|写 B|不同 LBA 数|
|---|---|---:|---:|---:|---:|---:|
|2 SeaBIOS|安装|0/0|991/2|991/2|507392|991|
|2 SeaBIOS|保存|0/0|23/12|23/12|11776|7|
|2 SeaBIOS|冷启|0/0|0/0|0/0|0|0|
|2 OVMF|安装|0/0|965/2|965/2|494080|965|
|3 OVMF|保存|0/6|23/18|23/12|11776|7|
|3 OVMF|冷启|0/6|0/6|0/0|0|0|

- QEMU 10.0.13，SeaBIOS 1.16.3 VBE 1024×768 / OVMF 2025.02 4M GOP 1280×800。Live 先确认 RAMFS，使用仅限本批标记盘的 install --test-target 和 install vd0 legacy 或 uefi，提示目标后确认，仅选中的新建合成 vd0。探查、选择均 0/0，光盘全程 0/0。安装写集：两者共有 0、35、2048..2049、2054..2055、2080..2087、3104..3111、4128、4131..5060、133120..133121、133126..133127、133152、134176；另 BIOS 1..32，UEFI 1..2、4129..4130、262111、262143。最后写语言扇区 35，再写 MBR 0；34 标记未动，计划外内容与原始夹具一致。
- 分开引导后核实 FAT32 DATA，先 df、ls 为空。write A.TXT old / write B.TXT before，edit A.TXT、:clear 后填 8 行各 64 字节加 LF（520 B）。Alt+F2：同名 write a.txt conflict 被拒，cat A.TXT 仍是 old；write B.TXT fresh。Alt+F1：:wq，df、ls、cat A.TXT、cat B.TXT。两固件保存阶段按首提示后的累计增量分别 4/3 → 8/6 → 8/6 → 14/9 → 23/12；再次独立冷启，df、ls、cat 两文件和盘 SHA 与保存后相同，提示符后无新增写或刷新。
- 由活动 MBR 或 GPT 双副本与 CRC、DATA 主备 BPB 复核，分区 [133120,260096)，每扇区 512 B、每簇 1 扇区，保留区 32、双 FAT 各 1024。保存只写 **133152、134176、135200..135204**，其余全盘遮去这 7 扇区前后 SHA 一致，含分区表、引导区、语言、DATA 保留区、盘尾。双 FAT 逐字相等；根簇 2，A 为 4→6，B 为 5，原 A 的 3 已释放（不声称擦除残留内容）。
- 每台完成后只读校核；mtype 提取引导 PE，DATA 使用短期稀疏切片，fsck.fat -n 返回 0；FSInfo 空余摘要保留未知值，工具提示 Free cluster summary uninitialized，未修复。安装后 0 files、1/124896 clusters，保存及回读后 2 files、4/124896 clusters。mtype 逐字核对 A 520 B、B 为 fresh 加 LF 共 6 B；检查前后切片和整盘 SHA 不变。四张 PNG 为两组实际 TTY1 保存及回读画面；TTY2 冲突由串口及中间计数佐证。

关键段（双固件均命中）：

~~~
VIRTIO-BLK: vd0 marked target 128 MiB
Available target: vd0 (marked 64/128 MiB disposable virtio disk)
Installation complete. Remove the live media before booting the target.
VIRTIO-BLK: vd0 installed 128 MiB
Files: FAT32 DATA (persistent).
TTY2 OS:/> write a.txt conflict
In use.
TTY2 OS:/> cat A.TXT
old
TTY2 OS:/> write B.TXT fresh
edit> :wq
Saved to FAT32 DATA.
FAT32 DATA /  4 reachable clusters (256 max), 1024 bytes/file
TTY1 OS:/> cat B.TXT
fresh
~~~

三轮实际共 2+5+2 个进程。QEMU 最高采样 134,164 KiB，工作区构建期间最低 430.574 MiB、客机期间最低 482 MiB，临时盘独立 tmpfs；结束后无 QEMU 残留且可重新取锁。校验表的 raw 为完整临时盘；protected masked 为将 7 个保存目标扇区置零后的全盘 SHA；LBA-list 为按写入次序将扇区号数组用 Python json.dumps 默认格式编码后取摘要。全量日志、夹具、磁盘和构建中间物不入仓。无额外原版 make smoke、AHCI、实机、用户态或断电恢复验收。
