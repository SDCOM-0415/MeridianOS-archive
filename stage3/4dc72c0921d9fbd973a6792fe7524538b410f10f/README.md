# 3A-3 / S3-EVENT：RAMFS 原子新增文件导致的直属目录变化

源码提交：16850cce3d8c670fb840b938995ad78de40da1a9  
Git tree：4a3e58cacf49f422e909dbcbfabcf7b3500d3ef8  
基线：113984a76b62fccb2acf849a303652c0a52b55df  
时间：见 build/verified-utc.log（UTC）。本地 Linux 容器，QEMU TCG，SeaBIOS VBE 与 OVMF GOP。无需代码托管 CI、Work 或远端测试。

## 范围

仅可信串行内核服务显式使用。与现有普通文件订阅共用一个路径/事件槽；同一次 RAMFS 原子写返回是否创建普通文件。目录须在登记时存在，按逻辑路径观察；只报告该写接口使直属普通文件新增，事件只要求重列，不提供内容、路径、读取权限或新用户接口。覆盖/追加既有文件、其他写入入口、目录创建/删除/改名、更深的子目录、挂载、设备、FAT32 DATA 与 ext4 不报告。未接用户 ABI、Shell/启动、真实盘或文件执行；未完成整项 S3-EVENT。

## 重建与测试

用精确源码独立检出；使用 Makefile 已校验的固定工具缓存（固定提交及逐文件校验并未绕过）。工具与环境版本见 build/tools.log。不要将夹具放入主仓。

1. stock：make BUILD=build all check，随后 make BUILD=build smoke；为 RAMFS_NOTIFY=0 / EVENT_SETS=0 使用两个干净 BUILD 路径，重复。tools/screens.py 接收两个参数 BUILD、输出目录；把实际原生 QMP PPM 无损转换为 PNG。
2. host：外部 bash tools/host.sh EVIDENCE，从源根编译真实 Rust VFS/RAMFS/Event/PIT 单元及 GCC ASan/UBSan 外置夹具；宿主不声称经过真实调度（宿主垫片模拟守卫，QEMU 才实测 parked worker）。
3. 另建同提交 detached worktree。调用外部 bash tools/fixture-build.sh EVIDENCE PINNED_CACHE，向其主循环和可信预 Shell 诊断点注入 tools/fixture.h；无产品源码差异，只为载荷空间裁剪未使用的 EARLY_ELF、ACCOUNT_DIRECTORY、SERVICE_PLAN（未执行或读取程序）。用 python3 tools/guest.py EVIDENCE/guest bios BUILD live，继而同样 uefi；另外运行 notify-cut 和 event-cut 并传其对应 BUILD。所有 Live 测试仅用只读光盘和隔离临时 scratch，COM1/PS2 两 VT；检查 guest 提示符前后的 QMP I/O （写操作、字节和 flush 始终为 0，初次启动读允许且之后不增长），同时比较前后介质 SHA-256。Stock smoke 的旧 VirtIO 往返会写并恢复自己的测试数据，不将其称为 Live 零写盘。
4. 宿主证明目录逻辑路径不跟随 rename；同名目录重建后新文件重新产生事件。真实 QEMU 测试正常文件 watcher 回归、两种 watcher 不能共占槽、跨类型 query 被拒、其他父/子孙/旧文件更新不唤醒；实际等待线程从 parked 醒来后使用普通 RAMFS 目录 FD 核对新增与旧快照。停止 RAMFS（预 Shell）和 VFS 分别唤醒关闭，重新启动和绑定拒绝旧代。
5. tools/audit.py 核对全部日志、双固件真实画面、统计和精确源码树；CONTENTS.sha256 校验脱敏后的文件。测试无下载新工具。日志仅对本地绝对路径进行脱敏；文中及夹具的 DATA 路径是合成负例，不表示真实用户内容。

## 首轮失败

首次链接缺 RAMFS provider Rust cfg（由 Make 中声明补齐）；第一次外置 host/guest 夹具错用 C 目录项字段，修为 name_len；第一次 stock 图片转换把 BUILD 和目的目录参数传反，实际双固件 stock 已通过，改参数后原始 QMP PNG 无损取得。原始失败保存在 failures/。完整的第一版 Live 临时夹具（1,036,800 字节）超过现有 BIOS 载荷上限（1,031,680 字节）；只裁剪该临时夹具不使用的组件，最终 Live 载荷为 1,015,296 字节，产品和上限不变。后续任何重试及其证据另存，不覆盖失败。
