# S3-VFS / S3-MEM：可选 RAMFS 单页普通文件与独立读快照

2026-12-24，云端 Linux x86-64，可信、串行内核维护路径。测试代码提交 `db8986c75f31aa0cd61c36f6f36f211d33f58eab`，树 `4fc257cd1a7dff4bf8e7990cdb0f8c6df9e42939`，父 `0fc3efe09885b1d396bbf56c4249a87c7f5b4fa4`。仅本增量，不代表 S3-VFS、S3-MEM 或阶段 3A 验收完成。

## 构建与边界

固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。分别执行 `nice -n 19 make -j1 REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`，并加 `RAMFS_PAGES=1` 复测。默认与开启均通过；Live 分别 1,018,368 / 1,026,560 字节，BIOS 上限 1,031,680，未取消默认功能。额外 probe 树仅给 shell_tools.c 加临时测试命令，1,029,632 字节，未进产品。stock check 的宿主 Shell 桩仍用默认配置；真分页路径另测。内存页选项填 2、off 或与 SHELL_RAMFS=0 同开均按预期拒绝。

32 个非根条目、两个 TTY、8 个共享文件槽；编辑器 4096 字节含 LF。位置读每次最多 1024，顺序读 1–64。触发大文件时通过私有提供者表尾一次重取整份副本，不拼接旧前缀。旧整文件写入、版本快照/刷新仍限 1024；权限、持久存储、磁盘和用户 ABI 不扩张。不是通用文件缓存或写句柄。

## 双固件 Live

本地 `bash scripts/guest.sh g1 default/bios default/uefi enabled/bios enabled/uefi probe/bios probe/uefi`，源工具的 qemu.py 构造参数；单客体 Q35 TCG / 1 vCPU / 256 MiB / 无网络 / SeaBIOS 与 OVMF。三组共六次只读 ISO 冷启通过，测试盘为临时副本，QMP 确认引导介质与测试盘从启动到结束写入、flush 均为 0，前后摘要相等。只构建 USB，未在本批启动 USB、测试真机、磁盘持久性或并发用户态。

通过 COM1 在真实 edit 中写入 8 或 32 行（每行 127 字节 + LF），再提交空行，拒绝上限外 1 字节；保存后 cat 逐字节比对，echo -o 追加超限失败，cp 后 PS/2 切 VT2 再 cat、df，回 VT1 后替换、删除并检查 free。探针另从真实 VFS 表取得按偏移和顺序快照，在替换、删除后分别逐字节读出 4096，核对固定捕获 RANGE、边界、所有者、重复关闭与归还两页。每固件原版和外部探针各一张 PNG，仅本地核对，此处只列摘要。

关键串口摘录：

```text
RAMFS /  1/32 slots used; 4096 bytes/file; volatile
File exceeds 4096 bytes. Line rejected.
Test: held two 4096-byte snapshots, fixed capture RANGE.
Test: both copies intact, EOF/owner/stale OK, two pages freed.
```

空闲 KiB 轨迹 / 文件内容 SHA-256：
```text
default/bios UTC 09:31:40–09:31:48: 255828 → 255828 → 255828 → 255828; sha256=9b2356cf234c13c3eb69b1b845bb4de00e64b3c076bfad1a9bc084f8750ef52f
default/uefi UTC 09:31:48–09:32:16: 207608 → 207608 → 207608 → 207608; sha256=9b2356cf234c13c3eb69b1b845bb4de00e64b3c076bfad1a9bc084f8750ef52f
enabled/bios UTC 09:32:17–09:33:01: 255852 → 255848 → 255844 → 255852; sha256=50ae1c4e2fe0e097f9569fc77e0b611cf867616ae460c9cd4e71476fe3752b4c
enabled/uefi UTC 09:33:01–09:34:06: 207632 → 207628 → 207624 → 207632; sha256=50ae1c4e2fe0e097f9569fc77e0b611cf867616ae460c9cd4e71476fe3752b4c
probe/bios UTC 09:34:06–09:35:40: 255848 → 255844 → 255840 → 255832 → 255840 → 255848; sha256=50ae1c4e2fe0e097f9569fc77e0b611cf867616ae460c9cd4e71476fe3752b4c
probe/uefi UTC 09:35:40–09:36:36: 207628 → 207624 → 207620 → 207612 → 207620 → 207628; sha256=50ae1c4e2fe0e097f9569fc77e0b611cf867616ae460c9cd4e71476fe3752b4c
```

## 宿主核对与失败记录

受控主机 `nice -n 19 bash scripts/host.sh host-final1`：Rust no_std RAMFS/VFS/模块注册表/EventSet/时钟对象，C memory.c 的真实页分配器在 64 页专用宿主内存上运行，module_services.c 使用真实表与惰性 TTY 依赖，额外开启刷新、删除通知与多订阅。模拟单线程调度和提供者错误；C 测试驱动及分配器启用 ASan/UBSan，表适配编译启用 UBSan，Rust 不冒称有 ASan 覆盖。回收以真实页计数和归还后清零为准。

```text
PASS lengths=0/1/127/128/129/1023/1024/1025/1026/2048/4095/4096; read/FD/EOF/clone/rename/capture/refresh/unlink/scrub
PASS edit 4096+1/insert/2TTY/clear/cancel/session reset/32 slots retry/subtree reclaim
PASS real physical exhaustion atomic writes, drafts, old snapshots, version/watch stability, descriptors, save transfers existing page
PASS release faults 1/2, 7 malformed/error tails, no DATA fallback, 8 slots, provider/vfs stop and restart
PASS peak=32 bodies+2 drafts+8 snapshot pages; same-slot replacement needs exactly 1 more free page, all recovered
PASS migration 1024->1025->1024, stable identity, exact +2 versions, guarded page ABI, zero-on-RANGE, old snapshots stable
PASS 4096 deterministic edit/copy/mv/replace/exhaustion/unlink/positional window/reclaim cycles
PASS checks=727683 physical_pages=64/64 callback_pages=3059
PASS old provider ABI size accepts fixed refresh and small snapshots; absent large tail refused without leaking a frame
PASS checks=114 physical_pages=64/64 callback_pages=0
```

中间版本尝试缩小 Rust 优化后缺少 memcmp / copy_from_slice::len_mismatch_fail；恢复标准 -O2 起初 Live 超限 1,536 字节，清洗例程停止反复内联后通过。默认路径一度产生 __rust_probestack 依赖，改为调用方暂存；最终两产品镜像均低于原上限。宿主首次 LSan 在 ptrace 环境不可用，关闭 detect_leaks 后重跑；未声称验证 LSan。
