# 3A-2 / S3-EVENT：可信协作内核 worker 完成观察

提交 76d52e2b2d3541e37862dc3e1f09cbcbe612bf25  
Git tree 4efdc05bdc91997ebb162d99da6066c1abc2736f  
基线 16850cce3d8c670fb840b938995ad78de40da1a9  
本地 Linux 容器，UTC 见 build/verified-utc.log；工具见 build/tools.log；SeaBIOS VBE / OVMF GOP，QEMU TCG。

## 范围

可信控制台服务为既有协作内核线程和同身份事件集合显式登记一个观察项。退出路径只在 IRQ 原子区锁存匹配的线程 ID；现有可中断的定时器服务泵发布，未注册额外 PIT 定时器、未知回调或轮询任务。完成可反复查询，既有独占 join 才负责释放栈与对象。就绪与 PIT 到期、等待截止、完成 FIFO、join 各自独立。关闭集合或移除源撤销旧凭据；已退出尚未 join 可登记，已回收的旧 ID 拒绝。未涉及用户进程/ABI/退出码、启动新任务、Shell、文件/卷或设备。

## 复现

- 用精确提交和 Makefile 的固定、按文件校验工具缓存。对默认、WORKER_EVENTS=0 和 EVENT_SETS=0 三个干净 BUILD 分别运行 make BUILD=… all check、make BUILD=… smoke。外置 tools/screens.py BUILD DEST 逐像素无损转换真实 QMP 截图。Stock 的旧 VirtIO smoke 会写入并恢复专用的测试数据，不把这类测试计入 Live 零写入。
- 源码根运行 bash tools/host.sh EVIDENCE。真实 Rust 事件与定时器对象链接到 ASan/UBSan 宿主夹具，调度一侧由小型 mailbox 状态桩模仿；真实调度、IRQ、join 和页回收只在后续 QEMU 记录中宣称。宿主覆盖满来源、完成 FIFO 及同时到期、上下文/所有者、以及 1,024 次待发事件关闭和复用。
- 独立 detached worktree 用 bash tools/fixture-build.sh EVIDENCE PINNED_CACHE 构建临时夹具。夹具仅把可信原生 callback 放入现有测试主循环，不发布到产品。为保持 BIOS 载荷使用 EARLY_ELF=0 ACCOUNT_DIRECTORY=0 SERVICE_PLAN=0，不装载或运行任何早期或新用户程序。三种模式分别用 python3 tools/guest.py EVIDENCE/guest bios BUILD live、worker-cut 或 event-cut，顺序用同命令运行 uefi。实际 COM1/PS2、两个 VT、独立一次性 PIT 来源和普通内核线程。读写计数针对只读 ISO 和隔离临时 scratch，Live 启动读取允许，之后读取不增加，写字节/次数和 flush 为零，介质前后散列相同。截图来自 QMP，不是绘图。
- tools/audit.py 验证源码、配置和各项截图/日志；解包后 sha256sum -c CONTENTS.sha256 复核文件。证据与失败均在外置目录，产品主仓不含夹具。

## 结论与负例

两种固件各通过正常、worker 摘除和 event 摘除的启动测试；默认/两种裁剪另通过 stock 双固件 smoke。54 张实图中，42 张为 stock、12 张为受控 Live。临时 Live 载荷都低于固定 BIOS 上限；调度器机器码与 timer/event Rust 对象和相应 stock 产品一致。实际发现的不合格线程、错误所有者、满事件来源及已回收 ID 均正确拒绝；无未预期的测试失败。故意失败的非法构建选项（功能开但依赖关闭、非法非布尔值）保留于 failures/。本次未覆盖真机、多核、用户进程等待和退出码。
