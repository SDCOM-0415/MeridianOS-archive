# 3A-3 S3-VFS：FAT32 DATA 停用后的另一终端编辑提示

2026-12-24 UTC，x86-64 Linux 6.18.64 独立容器。主仓 `aa53eb53b14528971d26f66770c629829b916ed0`。下列本地受验提交与主仓同树： `9be3859cac2cca4c88d3b270118919e9c2f52782`，树 `bb1e150226cc49718d86ce9f7825e82939a270e7`。基线主仓 `856f2d977e885a9a4efc206dc24a61f3aaa383bd` 与本地 `5f162ba46fa7140c9f81cdecc988539303097b9d` 同树 `4af660dfa82b1ca401109056449fe0e1dda93a16`。全量日志只列 [SHA-256 和结论](checks.tsv)。

## 改动边界

运行中 DATA 停用原本就会清除双方草稿，不会自动转存 RAMFS。原问题是另一 VT 还停在 `edit>`，其下一行却按 Shell 命令处理。现在只给仍显示 FAT32 编辑提示、但已无草稿的 VT 一次取消通知；丢弃这一条编辑输入，不记历史、不执行、不泄露对端路径和正文。下一条普通命令照常处理。触发失败的一端保留原错误，特别是目录写入或刷盘失败仍不确定是否提交。**“未保存”只说另一端被取消的编辑。** 停用时不保稿、不自动保存、不重试、不恢复，不改读写、授权、驱动、挂载和卸载策略，不声称断电安全、真机支持或整个里程碑完成。

## 宿主（17:25–17:30）

外置内存 DATA 回调，链接产品 TTY、Shell、模块表、FAT32、RAMFS 和可选语言包，不定义 OS_SHELL_HOST_TEST。平台和设备服务由夹具代替，工具模块保留真实历史记录接口，其它工具命令由桩跳过。Rust 1.85.1 的 module、fat32、ramfs、tty_input 用 `rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=2 -C no-vectorize-loops -C no-vectorize-slp`；C17，GCC 14.2.0 `-O1 -fsanitize=address,undefined -fno-sanitize-recover=all --param asan-globals=0`（泄漏检测关，Rust 未插桩）或 Clang 19.1.7 `-Oz`。

- 原版 `bash tests/check.sh compile`：39/39 符合旧行为，含三语、两个故障方向、读、普通写、编辑写、数据刷盘及目录刷盘失败共 30 个故障场景。
- 候选 `bash tests/check.sh asan 1 1 1`：首轮 10 项后挂回失败（夹具的无设备标志未复位），第二轮 80 项后简体输出与夹具的英文断言不符。仅改夹具；第三轮 165/165 通过。上述各轮产品 diff 均为 `92ef8d828dbda52f94f96fbd9cc1f364e6c71a93e2d4a2f46460385dab47985d`，与提交后 `git diff HEAD^ HEAD --binary` 一致。
- `bash tests/check.sh clang T R L`，T/R/L 依次为工具、RAMFS、语言包：111、011、101、100 分别通过 165、165、138、46 项；含 GCC 共 679 次通过（英语 257、简体 211、繁体 211，包含不同编译配置下的重复运行；无语言包的 46 项仅测英语）。验证 `:q`、Ctrl+C、成功保存、显式卸载与重挂、16 项满目录保留草稿和 `:p`、空闲终端、重开、回显关闭、旧编辑行已排队或仅部分输入、127/150 字节、Tab、上下键、键盘接口、历史及恢复后首条 `tty`。停用后 `write` 和 `df` 报 DATA 不可用，`echo -o` 不改投 RAMFS；这些后续请求没有设备读写或刷新。
- `python3 -B tests/layout.py`：Clang 对 x86-64 Linux 与 COFF 各 16 组开关，已有字段偏移、大小和对齐不变。启用 FAT32 时每 VT 的 `struct os_shell` 仅用原填充偏移 21 的一个 bool，默认大小仍为 11,144 B；文件、终端模块 v1 表不变。另过 7 组语法检查；简繁提示的 17 个非 ASCII 字符全在已有 504 个字形内。

关键输出（原版首行，其下为候选）：

```text
vt=2 peer :wq: :wq | Unknown command. Type help. | TTY2 OS:?>
vt=1 fault: ls | FAT32 DATA damaged or I/O failed; offline. | TTY1 OS:?>
vt=2 peer :wq: :wq | FAT32 DATA went offline. Edit cancelled without saving. | TTY2 OS:?>
vt=2 next write: write B.TXT after | FAT32 DATA unavailable. | TTY2 OS:?>
vt=2 full: :wq | FAT32 DATA directory or disk full. | edit>
```

## 干净构建与预检（17:31–17:39）

固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 离线复核 11 项。Clang/LLD 19.1.7、NASM 2.16.03、GNU Make 4.4.1。各自干净检出，313 个源文件逐个比对。命令前缀 `nice -n19 make -j1 --no-print-directory VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328`。默认 `tools all check iso usb` 通过，surface、boot-map、tty、console、shell 均执行；另两组为下列开关加 `tools build/live/bios-kernel.inc`，仅验证布局。与此前同配置的 PE 和 Live 容量、shell-modules.cfg 均一致，BIOS 仍限 1,031,680 B。未改 Makefile、CI 或默认功能。

|开关|普通 PE B|Live B|余量 B|
|---|---:|---:|---:|
|默认|476,160|1,017,344|14,336|
|RAMFS_PAGES=1 RAMFS_TIMES=1|481,280|1,028,096|3,584|
|上行再加 SCHED_TTY_BUDGET=1|481,792|1,029,120|2,560|

xorriso 1.5.6 提取默认 ISO，核对根 EFI、ESP 内 EFI 和 BIOS 光盘偏移 18,432 处均与 Live 逐字一致。USB 镜像核验 LBA 33 和 FAT 文件，未尝试 USB 启动。

`bash tests/media.sh` 在私有 tmpfs 使用产品 MBR 编码、DATA 布局和内存 FAT32 接口生成非引导的 64 MiB 母盘；无安装或设置标记，唯一分区 LBA 2048 起、126,976 扇区。两文件 GOOD.TXT、TEST.TXT 正文分别在 LBA 4129、4130。mtype 逐字核验；fsck.fat 4.2 -n 返回 0，2 files, 3/124896 clusters；FSInfo 未初始化空闲计数提示符合布局。宿主重挂只读对照 13 读、0 写、0 刷新；仅 `cat TEST.TXT` 正常读取其正文一次。此处尚无故障。

`bash tests/guest.sh --preflight` 只核输入和命令，不启模拟器。四个菜单完整快照逐字匹配，40 个歧义样本均拒绝。仅允许 vd0 → vd0p1 → Mount → 确认挂载结果后 Ctrl+C，任一状态不一致即停止；不选安装、格式化、删除，不在客机输入保存指令。

## 默认 Live 双固件（17:40:54–17:41:19）

**首轮通过 2/2。** 按六脚本清单摘要锁定外置 `bash tests/guest.sh --run`。独占串行两台 QEMU 10.0.13，`-machine q35,accel=tcg -smp 1 -m 256M -nodefaults -device VGA -nic none -boot strict=on`。只从只读默认 ISO 启动；OVMF 代码只读、变量私有副本。额外挂 `-drive if=none,id=target,format=raw,snapshot=on,rerror=report,file=blkdebug:<配置>:<母盘>` 和 `-device virtio-blk-pci,drive=target,disable-modern=off,disable-legacy=off,vectors=0`。母盘、ISO 权限 0400，核验进程只读文件描述符及前后 SHA 相同。客机看到的是可写临时 qcow2 覆盖，而非只读 Virtio 设备；两台不共享覆盖层。无真实磁盘、热插拔或产品故障入口。[QEMU blkdebug](https://www.qemu.org/docs/master/devel/testing/blkdebug.html) 只为 `read_aio` 覆盖的 LBA 4130 设一次 EIO（errno 5）。

每台经 COM1 输入和 Alt+F1/F2 切换，共 23 步，26 组 QMP 计数采样。启动 `MODULE unavailable id=6 status=-7` 是没有自动 DATA 时的可选 FAT32 初始化失败，Live 初始 RAMFS；明确 Mount 后两端 `df` 均为 FAT32 DATA。VT1 正常读 GOOD.TXT，`:q` 后首个 `tty` 成功；VT2 编辑 NOTE.TXT，`:p` 先可正常预览。VT1 读 TEST.TXT 时发生唯一故障。两台均观察到同一条单扇区读请求 `sector 4130 nsectors 1` → `ret -5` → `status 1`，QMP 一次 BLOCK_IO_ERROR（target/read/report），COM2 一次 `VIRTIO-BLK: FAIL invalid completion or I/O error`。其后目标盘无新请求。串口摘录：

```text
[VT1]
TTY1 OS:/> cat TEST.TXT
FAT32 DATA damaged or I/O failed; offline.
TTY1 OS:?>
[VT2]
edit> :p
FAT32 DATA went offline. Edit cancelled without saving.
TTY2 OS:?> tty
TTY2 canonical echo=on intr=on
TTY2 OS:?> history
History (this terminal):
1  df
2  edit NOTE.TXT
3  tty
TTY2 OS:?> df
FAT32 DATA unavailable.
TTY2 OS:?>
```

|固件|vd0 成功读：初屏／挂载退出／故障前／停止|失败读|光盘读|vd0 和光盘写／刷新：启动、交互各段|
|---|---|---:|---:|---|
|SeaBIOS VBE 1024×768|2 / 30 / 34 / 35|1|503|均 0 / 0|
|OVMF GOP 1280×800|2 / 30 / 34 / 35|1|57|均 0 / 0|

四帧 QMP 原生 PNG 均在本地目视核对，档案仅列摘要。VT1 只示本端错误，VT2 显示自己的历史输入和一次取消提示，不见 VT1 的路径或其他正文。VT2 顶部 RAMFS 是初始欢迎记录，不代表故障后的状态。客机只覆盖默认英文 Live 显式挂载后普通文件读错；简繁、写错、刷盘失败和满目录为宿主检查。本批未测已安装系统、真机或 USB 引导，也未另跑 `make smoke`。
