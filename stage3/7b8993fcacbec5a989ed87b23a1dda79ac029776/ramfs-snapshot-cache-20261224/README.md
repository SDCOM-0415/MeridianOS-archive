# 源码对照

审阅提交 `7b8993fcacbec5a989ed87b23a1dda79ac029776` 与下述本地测试提交为同一源码树 `6bf0c19561990b04f19dba20e342993e6851b0e6`。主仓 main 未改、无远程 CI、未发版。

# 3A-3：RAMFS 只读快照页复用

2026-12-24 UTC；候选 `da72edd35095d1b3b37a0ad489562f29d958f1c3`，树 `6bf0c19561990b04f19dba20e342993e6851b0e6`；父 `163390289d8fba7b4ffe122aa922cbd1e39ae9b9`。父树 `7c2928098354beb47db020b2cf619c912fdcce81`。仅本增量，S3-CACHE 未结项。

## 结果与代价

仅在 `RAMFS_PAGES=1` 下，同一可信所有者同时打开同一 4096 B RAMFS 文件，交错使用原有四个位置句柄和四个顺序描述符。宿主在实际分配器与目标快照页的 memcpy 处计数；不把首次创建文件算作打开，不把读出到调用方的复制算作填页：

```text
parent       checks=8  alloc=8  fills=8  copied=32768  hits=0
candidate    checks=8  alloc=1  fills=1  copied=4096   hits=7
old/null key checks=8  alloc=8  fills=8  copied=32768  hits=0
```

本例少分配 7 帧、少复制 28,672 B；分页配置 VFS 对象 BSS 16,857→17,433 B（+576）。这不是耗时比较。只复用打开期间的单页（偏移 0，长度 1025–4096）；不同所有者不能共享。仍先检查当前路径和后端，再核对身份、内容版本、长度。若存在候选但未命中，填页前须再解析一次；最后引用关闭或 VFS 停止即清零归还。没有空闲缓存、用户映射、执行入口、持久卷或写回。

## 构建与容量

Linux x86-64 隔离容器，Rust 1.85.1、Clang/LLD 19.1.7、NASM 2.16.03、GCC 14.2、GNU Make 4.4.1、Python 3.13.5。固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，离线缓存经 `make tools` 校验。默认、分页和独立探针三份源文件均逐项核对候选 304 个文件；两种组合按工程的配置依赖切换。各次 `all check iso usb` 含 5 个原生测试目标与 23 项 Python 单测；其中 QEMU 工具单测不算实机启动。

```text
nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [选项] all check iso usb
选项                       父 Live B    候选 Live B    余量 B
默认                       1019904       1019392       12288
RAMFS_PAGES=1              1026048       1026048        5632
分页 + RAMFS_REFRESH=1     1027584       1028096        3584
分页 + RAMFS_TIMES=1       1030144       1030144        1536
分页 + 外部探针                  -       1029120        2560
```

上限 1,031,680 B 未改。默认配置清单 SHA256 `5534819e77c17a514372499c08b629916b82d0a8d4aef6cc87399daf189895a9` 一致，81 项对象清单与 587 个 `os_*` 映射符号名不变。代码段仅 `vfs_read.rs.obj` 变化（19,120→18,789 B）：按唯一标记共用查找，先区分句柄类型再核所有者。默认 Live `.text` 虚长 372,999→372,647、文件对齐长度 373,248→372,736，`.rdata` 虚长均 616,163 但内容不同（含内嵌系统）。默认镜像不是字节一致。仅分页配置的模块桥使用 `-Oz`；不裁剪功能。

## 宿主用例

外部工具以 `rustc -C opt-level=2 -C panic=abort -D warnings` 构建真实 VFS、RAMFS、模块、事件与计时对象；`GCC -O1 -fsanitize=address,undefined` 检查 C 适配器、memory.c 和测试驱动，Rust 未插桩，未启用 LSan。使用 64 个合成物理页、链接包装分配/释放、memcpy 与提供者回执。TTY、时钟、内存中的 DATA 与试用根提供者是夹具，并非真实卷或权限系统。

- 默认：0–1024 B 全部长度，8,200 次打开，266,298 个断言，零快照页分配。
- 分页增强宿主组合同时编入重命名、通知、多观察者、删除通知及私有刷新；TIMES 关/开正常表分别 240,785 / 240,878 个断言，64/64 页归还。每组含固定种子 1fe43820 的 16,384 步模型：3,476 次保存，1,115 次删除，4,153 次打开，4,147 次循环内关闭，余项收尾。该宿主组合不代表对应全开 Live 可装入。
- 包括 1024/1025 分界、8 个不同页面与满槽、物理页耗尽时同主命中与异主失败、同长修改、改名、复制、替换、截短、删重建、旧内容与独立游标、跨主/跨命名空间拒绝、RAMFS 停用和 VFS 停启。切换 DATA 或试用根后，同路径的新命名空间打开不会命中隐藏文件；后端缺失、I/O 故障与撤销均不回落。
- 旧表短尾或空扩展按原独占方式读取；缺必需入口拒绝。错误、违规返回值、错误键/长度和已实际释放后模拟错误回执均不发布新引用。用宿主屏障在命中尚未发布和末次关闭期间交叠调用，观察 BUSY，槽复用后的旧标记不能减引用。只验证原串行服务的保护，不宣称生产并行、可恢复任意模块泄漏或 SMP。

执行入口（独立验证目录内，非产品命令；父版计数见 `host-1` 首段，最终候选见 `host-final`、`host-times-final` 和 `host-off-1`）：

```text
bash host.sh parent 0
bash host.sh src 0
bash host.sh src 1
bash host-off.sh src 0
```

## 双固件只读 Live

独立运行器基于固定工具 `qemu.py` 构造受控设备，公共锁内逐台启动默认、原版分页和分页探针，各 SeaBIOS 与 OVMF 一次。等价参数：`-machine q35,accel=tcg -m 256M -smp 1 -nic none -display none -monitor none -S -qmp stdio`。仅挂载指定 Live ISO、2 MiB 合成 virtio 夹具副本（两者均 `readonly=on`）；UEFI 使用只读固件和独立的易失变量副本。QMP 检查两块介质只读、初末读写计数与 flush；运行结束复核物料 SHA256。达到断言后由宿主终止客机，不算正常关机验证。

- 默认每文件 1024 B，分页 4096 B。以 127 字符加 LF 的固定行写满，拒绝追加 1 B，保存并逐字核对 `cat` 和副本，拒绝超限固定接口追加；通过 PS/2 切换 VT2 核对副本，返回后替换、删除和复查 `df`、`free`。两种产品均须不识别探针命令。
- 探针仅在隔离副本用 `-f Makefile -f ../verify/probe.mk` 给 `shell_tools.c` 外部附加检查代码。打开同一 4096 B 文件的按偏移句柄和顺序 FD，固定捕获报 RANGE，两者仅多占一帧。替换、删除后分别按 1024 B 与 64 B 分段核对最初的 4096 B；拒绝跨主和重复关闭，首个关闭不归还共享帧，末次关闭归还一帧。

独立运行器参数：`bash guest.sh cache1 default/bios default/uefi pages/bios pages/uefi probe/bios probe/uefi`。6/6 首轮通过（UTC 12:26:45–12:29:21）。两块介质首尾 SHA256 一致，QMP 初末写入与 flush 计数均为 0，命令阶段未新增介质读取。默认两次核对串口与 QMP；分页原版和探针还各留两张本地 PNG，逐张查看（SeaBIOS 1024×768，OVMF 1280×800）。原版可见追加超限提示、删除后 0/32 和可用内存恢复。两个探针画面都显示：

```text
Test: positional and FD share one 4096-byte snapshot page.
Test: both reads intact, owner/EOF/stale OK, last pin freed.
```

探针可用内存（KiB，打开两句柄前→打开后→替换并删除两文件后→最后关闭后）：SeaBIOS 255964→255960→255968→255972；OVMF 207744→207740→207748→207752。探针内还核实了关闭首个句柄时空闲页数不增加。

本次验证的输入摘要（SHA256）：

```text
d3c1a558ad220e77a4412048c8d96b44f8c2b41c7ad2a4ecfe522a4b122fe067  QEMU
fc6d2ea888862e6b26d53fb877ab712324726eb8f44eb6baf076c64a31f1c3fb  bios-256k.bin
624e06de18b4fa535e90db7160d00d3d07d206422b89999bf1e27d920264e4e0  OVMF_CODE_4M.fd
5d2ac383371b408398accee7ec27c8c09ea5b74a0de0ceea6513388b15be5d1e  OVMF_VARS_4M.fd
d311e3e24c2907f5d7306f82c5b655d34669bfbd84c010fd15e1b183037454e9  qemu.py
df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597  virtio-test.img
cbf2a61045c46aa8cb2641b6eb79b44b377c810afb06890deb222696c27e6d6f  guest.py
1f7846992a22992af5c30a220366f2552b62fbee5c9bcd724f43be8d0ea6a36c  guest.sh
e7782ea9564370e52f8ee6fb62d8fd4801684eafeaa19d5aeb8e997640909732  probe.h
2f9ce220440726095c5a7a2691b9ef92645c853df361033188bc1227c4b6ed6f  probe.mk
6ce27095de01084eaf1c3fc1ac63bfaa9ae61bf84faccdb542fcbc535f8b5638  guest guard
acc15762af41e0c02aa15a6d18a0ddd177fe0b9c8597bab9ca0f4c63c420d26b  host.sh
616b41791de305bf67bcdef07b55a29fc36ece010ff9705cbbfc6ae5801463e6  host.c
734b85554ac49c14caa667a7cefa90d75f2b6eee9054622dc2cb4a55fe48885c  providertest.c
3ba5cedfe21762729e420fce5bfabfddf0124a1da87a096a6b293ac9c0444837  host-off.sh
11f6198e07ec7cc5211d6a0b1170e9569299c845620841e1490236f6a01ed07c  host-off.c
14ab6d39e2bb9c526a72e5b3259b1f4246943aedf2c9d35d65e859c587e1be8a  provider-off.c
```

## 过程记录与未验范围

- 初稿编译因 `MAX_KEYS` 仅参与常量断言而触发 `-D warnings`，实际用它限定候选数组后通过。早期分页 Live 余量过小，调整共用查找/读窗/关闭与可选 C 桥编译。Rust 体积试验出现目标环境没有的 memcmp 或切片错误处理等未解析依赖，未采用；最终 Rust 保持原优化选项。
- 审计先后因匹配到原已存在的内核 `os_panic`、以及比较 Clang COFF 对象时间戳而拒绝。核对父版符号、只读比较 COFF 非时间戳字段后通过；未改镜像或对象。探针与分页原版的 RAMFS、VFS Rust 对象逐字相同；C 桥仅 COFF 时间戳不同。81 项中 31 项逐字相同，48 项仅该时间戳不同，余两项为外部探针所在 `shell_tools.c` 和内嵌系统载荷。未向产品加入测试命令。
- 不覆盖标准 smoke、已安装系统、USB 启动、可写磁盘、真实外部文件系统、断电、真机、KVM、SMP、动态模块跨版本混装或所有开关的任意组合。私有表回退仅针对相同编译选项中缺少新增尾部的情况。不把本次工作称为通用缓存、根卷或 3A 完成。
- `media.tsv` 给出构建及主要产物摘要；`logs.tsv` 给出包含草稿与失败尝试的全量原始日志 SHA256 及结论；`guests.tsv` 记录每台客机的关键计数、原始日志及本地 PNG 摘要。仅交付文本，原始日志、测试磁盘、PNG 和构建产物不进入存档。
