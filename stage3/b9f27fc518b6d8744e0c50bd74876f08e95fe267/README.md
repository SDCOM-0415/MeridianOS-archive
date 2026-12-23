# 3A-3 / S3-VFS、S3-EVENT：RAMFS 无替换原子改名通知

提交 75835a342241259e4b1ad2df395b2b4b833a96b4  
Git tree d631e1939577da8784efe093179099c894ead6cb  
基线 a45f4b328fa261e9f17281bca914f6f51a26c28a  
本地 Linux 容器；UTC 见 build/verified-utc.log；工具见 build/tools.log；SeaBIOS VBE / OVMF GOP，QEMU TCG。

## 范围

只接 VFS 的可信 RAMFS 无替换改名入口，不改变实际改名、权限或路径校验。RAMFS 事务成功后，在原串行 VFS 锁与调度守卫内更新同一个既有 watcher；然后释放锁供被唤醒线程运行。文件匹配源或目标的完整逻辑路径，目录匹配源或目标的准确直属父路径，同一个目录只推进一次版本。通知只要求重读/重列，不携带文件内容、路径、可访问权限或新 ABI。旧确认不撤回新变化，关闭和注销使旧代次作废。拒绝、冲突、活动草稿、无效路径和无关变更都不能伪造通知；事件层故障不反转已经成功的改名，记录新的版本供查询刷新。Shell mv、删除、持久文件系统、挂载、引导、装载执行和用户态均不接入。

## 复现与证据

1. 用精确源码和 Makefile 固定工具修订/逐文件 SHA-256 校验缓存。干净 BUILD 分别 make all check、make smoke，覆盖默认、RAMFS_RENAME=0、RAMFS_NOTIFY=0；两种裁剪相互独立。tools/screens.py BUILD DEST 从 Stock 的 QMP PPM 无损转换。Stock 旧 smoke 在专用测试盘验证 VirtIO 读写并还原，不计为 Live 零写。
2. 从源码根执行 bash tools/host.sh EVIDENCE。真实 Rust RAMFS/VFS/Event/PIT 对象与 C ASan/UBSan 夹具；宿主人工模拟守卫失败，分开验证事务前不改名、事务后即使事件嵌套守卫失败也返回成功，普通描述符看见新文件后查询重新发出挂起的版本。覆盖两端、直属父目录、重命名与原写入的版本、所有者、容量、FIFO 并存、过期、Shell mv 和更深子目录的排除。
3. 独立同树 detached worktree 运行 bash tools/fixture-build.sh EVIDENCE PINNED_CACHE。外置临时内核夹具，只是合成文本和可信原生等待回调；裁剪不使用的 EARLY_ELF、ACCOUNT_DIRECTORY、SERVICE_PLAN 以控制现有 BIOS 载荷，不装载或执行额外程序。随后对 bios、uefi 按顺序运行 python3 tools/guest.py EVIDENCE/guest FIRMWARE BUILD live、rename-cut、notify-cut（各自 BUILD）。默认四个真正 park 的线程依次看见源、目标、源父、目标父改名；检查覆盖冲突、忙、无关父、Shell mv 无事件及同父目录去重，查新旧文件、目录 FD；实际 VFS 停止/重启和 CONFIG 通知、已有原子写通知回归。COM1 与 PS/2、两个 VT 正常，真实 QMP 截图。只用 Live ISO 和隔离临时 scratch，启动允许读取，提示符后不增读；写字节/请求/flush 始终为零，介质哈希前后相同。
4. 解包按 CONTENTS.sha256 校验，运行 python3 tools/audit.py。临时夹具与 stock 的相关 Rust provider 代码一致。首轮 notify-cut 只因外置夹具的共享帮助函数编译条件错而失败，原日志保留，未改产品。测试未涵盖真机、多核、事件向应用暴露或跨文件系统改名。

默认及两个独立裁剪的 clean all/check、stock 双固件和 6 轮 Live 均通过；42 张 stock 与 12 张 Live 实图，首轮外置夹具失败保留。最终临时 Live BIOS 载荷分别为 1,016,832／998,400／994,304 字节，不修改既有 1,031,680 字节上限。
