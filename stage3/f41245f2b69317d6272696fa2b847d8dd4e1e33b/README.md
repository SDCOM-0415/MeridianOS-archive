# 3A-3 / S3-VFS：RAMFS 普通文件无替换原子重命名

提交 a45f4b328fa261e9f17281bca914f6f51a26c28a  
Git tree 5c6f53bf082e9649bd97fbf882e6c3dae5b0d241  
基线 76d52e2b2d3541e37862dc3e1f09cbcbe612bf25  
本地 Linux 容器；UTC 见 build/verified-utc.log；工具见 build/tools.log；SeaBIOS VBE / OVMF GOP，QEMU TCG。

## 契约

版本化尾部可选入口仅供可信控制台服务、持有 VFS 引用时使用。既有普通文件改名到空缺的规范绝对路径；两个父目录必须属于当前同一个易失 RAMFS，可以是不同的既有目录。无复制、分配第二条目或覆盖；目录目标不解释成 Shell mv 的目录缩写。源或目标的活动编辑草稿阻止改名；失效但仍锁定的绑定和保留命名空间拒绝，无挂载回退。旧文件与目录快照不变，后续 lookup 与新快照见新名称。现有文件/目录 watcher 不报告 rename，旧 Shell mv 不改。无用户接口、真实盘写入、权限、更根、文件/程序执行。

## 重建与实测

1. 用精确源码独立检出和 Makefile 的固定提交/逐文件 SHA-256 校验缓存。干净 BUILD 分别 make all check、make smoke，覆盖默认、RAMFS_RENAME=0、RAMFS_NOTIFY=0。外置 tools/screens.py BUILD DEST 将真实 QMP PPM 无损转换；原版 stock smoke 会在专用测试盘验证旧 VirtIO 读写并还原，不算 Live 零写。
2. 自源码根调用 bash tools/host.sh EVIDENCE。真实 Rust RAMFS/VFS（及原正常只读描述符）链接外置 C ASan/UBSan 夹具，用外置私有 seam 仅设置内存中的现有绑定标志，验证活动/已失效绑定均在 provider 前拒绝；不调用挂载、开设备、根卷或加载流程。覆盖两端活动草稿、RAMFS 锁重入、保留/非规范路径、已满 RAMFS 中 1,024 次双目录往返以及原样 1,024 字节。测试中的 DATA 字符串是人工构造负例。
3. 另建同提交 detached worktree，用 bash tools/fixture-build.sh EVIDENCE PINNED_CACHE；夹具只放在临时主循环，不推入产品。裁剪未使用的 EARLY_ELF/ACCOUNT_DIRECTORY/SERVICE_PLAN 以控制既有 BIOS 载荷上限，不装载或执行任何新程序。依次 python3 tools/guest.py EVIDENCE/guest bios BUILD live、rename-cut、notify-cut（传各自 BUILD），再依次运行 uefi。真实 COM1/PS2 两 VT、固定只读 Live ISO、独立临时 scratch。已有普通 VFS 文件/目录 FD 能观察旧快照与改名后的新文件内容/目录；旧 Shell 目录式 mv 同样正常。QMP 在提示符后读取不增加，且全程统计写字节/次数、flush 为零；介质前后 SHA-256 一致。
4. 解包按 CONTENTS.sha256 核验并运行 python3 tools/audit.py。Stock 与外置夹具的实际 RAMFS/VFS provider Rust 对象逐字节相同；保留首轮失败与故意拒绝的构建选项。

## 首轮失败

首次 freestanding 链接因路径切片带 Rust 边界异常依赖失败；改为显式有界 get 后重建，未添加宿主胶水或绕过验证。原始失败日志见 failures/。本次未覆盖真机、多核、持久卷目录一致性、可替换 rename、目录改名或任何开放的用户权限/接口。

默认、改名裁剪和事件裁剪的各项宿主构建与双固件 stock 全部通过；实际 Live 6 轮均通过，截取 42 张 stock 与 12 张 Live 真实屏幕。正常 Live 证明原文件/目录快照保持、同父与跨父两次改名、新路径与新目录可见、旧路径消失，两个 notifier 都保持空；两种裁剪分别证明旧 Shell mv 仍工作和改名不依赖事件。实际夹具载荷依次 1,004,544 / 992,768 / 995,840 字节，均低于固定 BIOS 上限 1,031,680 字节。
