# S3-MEM：内核通用虚拟块按需建立和回收叶表

2026-12-24 UTC，Debian 13 x86-64 本地容器。单独的候选提交 `506b06229168b702deb69d87d4309754167465c9`，树 `0835d7ec2802ab7f6103f1bd756fd3b74f8aaa87`，父 `0fc3efe09885b1d396bbf56c4249a87c7f5b4fa4`。这是增量验证，不是合并树或 S3-MEM 整体验收。

## 范围和对照

- HAL `src/arch/x86_64/paging.c` 的 `prepare_window`、`window_slot` 和 `os_kvmem_{map,unmap}_page_v1`：在既有 32 MiB 窗口中保留两张上层表及两张栈叶表。通用块按占用的 2 MiB 区间共享一张 4 KiB 低地址叶表，无用户映射或权限变化。首个数据页失败不发布目录项，后续失败按原 Rust 分配器的前缀撤销路径释放空表。最后一页和目录项撤销后，先本核失效，再擦除回收。
- 对两个版本实际执行相同的建窗 C 函数，在同一 24 页可用池中检查目录、栈区与通用区。**空窗固定开销从 18 页降至 4 页，归还 14 页（56 KiB）**。完整占用通用区时仍需 14 张表，并非每种工作负载都节省 56 KiB。
- `include/os/kvmem.h` 仅改注释。两个 COFF 目标的 10 个外部代码符号名一致。更新设计与路线图的实际行为，原有勾选、标题、链接目标和代码围栏不变。README、启动手册和决策未定义 18 页固定开销，页表仍在 4 GiB 以下，无需改变架构约定。

```text
PASS boot RAM=24 parents=2 stacks=2 blocks=14 pinned=18 free=6
PASS boot RAM=24 parents=2 stacks=2 blocks=0 pinned=4 free=20
```

## 可复核的构建和宿主结果

Clang/LLD 19.1.7、NASM 2.16.03、Rust 1.85.1、GCC 14.2、xorriso 1.5.6。固定 GitHub Raw 缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，经原 Makefile 逐文件验证。下列 `harness/` 是独立验收夹具，不在主仓或该精简记录中。

```sh
nice -n 19 make --no-print-directory -j1 VERSION=dev tools
nice -n 19 make --no-print-directory -j1 VERSION=dev all check iso usb
nice -n 19 bash harness/host.sh h04 clean
nice -n 19 bash harness/compare.sh c01
nice -n 19 bash harness/split.sh x01
nice -n 19 bash harness/pressure.sh x02
nice -n 19 bash harness/assemble.sh p01
nice -n 19 bash harness/run.sh check
```

- 预构建 b01 和最终干净检出 b02 均通过 5 个宿主程序（surface、boot-map、tty、console、shell）和 23 项 Python 测试。实际回读 ISO、El Torito ESP、USB FAT、BIOS CD 和 BIOS USB 五处 Live PE，逐字节相符。普通 PE 477,184 B，Live PE 1,019,904 B（比父版多 1,024 B；1,031,680 B 限额尚余 11,776 B）。构建输出仅保留摘要。
- h01：外置夹具局部计数与物理分配器同名，编译失败 `conflicting types for 'frames'`，改夹具名称。h02：运行环境不支持 LSan，`LeakSanitizer does not work under ptrace`，退出 1。仅停用该检查；不声称 LSan 通过。h03 两种 NX 设置各 8,192 步通过，但随机样本未出现空间不足；h04 另加显式碎片场景和长块，重新通过。
- h04 编译真实 `memory.c`、`paging.c` 窗口与 `kvmem.rs`，C 端 GCC C17 -O2 ASan/UBSan，Rust -C panic=abort -C opt-level=2。以记录器替换宿主不能执行的 `invlpg`，调度保护和硬件 A/D 位为模型；不把宿主检查当作实际硬件失效。NX 开、关两种各 8,192 步，对照独立首次适配和叶表计数模型，各 4,029 次成功、167 次无可用区间，页数恢复至 8,396/8,396。
- 13 种新表及 6 种共享前缀的不足路径、刚好够用、失败不消耗代次、128 条记录、四段 896 页空洞拒绝 897 页、完整合并、栈区 1,022 页与两侧保护、通用区 7,168 数据页及 14 张表全部释放，8,204 帧逐字清零。使用 UBSan 单独模拟低地址 5 页和 5 GiB 起 520 页：低表可配高地址数据，低表帧不足时失败并回收，不使用高页作表。
- x01：另以 UBSan 实测合成跨界页池，最末低页 0xfffff000 可用作叶表，首个高页 0x100000000 只作数据。64 轮先拒绝 513 页、再成功映射 512 页，最大连续空闲区每轮均恢复到 526/526 页。
- x02：申请跨两张表的 513 页，从空闲 0 页到 514 页逐一试验。515 次均不发布句柄，撤销的成功前缀合计 131,840 个映射，逐个对照失效回调与页归属。空闲 515 页时首次成功，代次为 1，归还后重新得到 8,396/8,396 页。
- p01：独立普通 PE 外置内核调用方 `make -j1 -f Makefile -f ../harness/probe.mk VERSION=dev all`，78 个目标仅 main.c.obj 有变化；物理分配器、Rust 虚拟分配器和 x86 分页目标与原版逐字节相同。预检只核对环境、工具和镜像摘要，不等于实际启动。

## QEMU 回归

单核 Q35 TCG，256 MiB，禁用网络和 KVM。SeaBIOS 或 OVMF 4 MiB 固件与独立临时变量副本，按独占锁顺序启动。下列名字中 ordinary 是单独外置调用方，smoke/iso/usb 是未修改的默认产品。

```sh
nice -n 19 bash harness/run.sh q01 bios:ordinary uefi:ordinary bios:smoke uefi:smoke bios:iso uefi:iso bios:usb uefi:usb
```

外置调用方在调度器初始化后运行，先占用测试客机的空闲页，再检查余 1 页时首张未发布表的回收、余 3 页时的前缀撤销与恰好分配成功。另在 511 页旧块仍有效时将剩余页降到 2，尝试跨 2 MiB 新建两页；失败后旧块的首尾字仍正确。随后成功建立、先释放旧块、复核跨界新块，再释放最后两页。32 轮用不同临时占用量在相同虚址申请，检查页面清零。整窗 7,168 个数据页逐页读写首尾字，占用恰为 7,182 页，最终恢复空闲页基数。

两次实际屏幕与串口均显示以下结果；检查数含夹具的逐页占用和归还，不是独立工作量：

```text
SeaBIOS VBE 1024x768
KVT all 7168 data + 14 tables PASS pages=64375/64375
KVT PASS checks=272969
OVMF GOP 1280x800
KVT all 7168 data + 14 tables PASS pages=52400/52400
KVT PASS checks=225069
```

09:37:49–09:43:34 UTC，8/8 通过，结束时 QEMU 进程数为 0，非阻塞复取锁并释放成功。[逐次记录](guests.tsv) 使用 UTC。普通默认版运行 `make -j1 VERSION=dev smoke-bios`、`smoke-uefi`，双固件冷启动与系统复位、页和小堆、PS/2、PIT、调度、双 VT 切换恢复通过；包含专用 Virtio 临时盘写入及恢复，末尾的受控异常为原有测试预期，不记为零写。另四次从只读 Live ISO 或 raw USB 冷启动。两次外置调用方和四次 Live 均检查串口、PS/2、VT1/VT2，介质和合成测试盘摘要不变，QMP 数据盘与启动介质累计写入、flush 均为零；由宿主终止这六台客机，不算正常关机测试。

[首次内存采样](boot.tsv) 对照父候选已有记录（相同默认功能，父版开启可复现构建，非本次另启）。六种组合的 `total_pages - free_pages` 均减少 14 页。普通 PE 可管理总页数不变，空闲页 SeaBIOS 64,368→64,382、OVMF 52,393→52,407。Live 载入映像从 5,070,848 B 增至 5,074,944 B，额外占用一页，因此四次 Live 的空闲页**净增 13 页（52 KiB）**，不是净增 14 页。

完整日志仅保留 SHA-256 和结论，见 [checks.tsv](checks.tsv)。没有打包镜像、工具、原始帧、压缩包或新增公开图片。未覆盖 SMP、真机、长期压力、运行时大页拆合或进程隔离；不关闭 S3-MEM 和阶段 3A。
