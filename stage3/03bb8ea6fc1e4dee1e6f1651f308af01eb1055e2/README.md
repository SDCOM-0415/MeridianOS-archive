# Meridian OS 3A-2：绑定协作 worker 的内核 IPC RECV 授权

精确候选、树、正式父见 source.txt；容器内 x86-64 固定 Clang/LLD 19.1.7、Rust 1.85.1、QEMU 10.0.13 TCG，实际 SeaBIOS/OVMF。只限 BSP 可信内核合成纯数据，不接 view、用户态、运行管线、磁盘、权限或执行。

- tools/build.sh <构建目录> <已知固定缓存> [IPC_RECV_WORKER=1] 干净运行 all/check/iso/usb，Make 核验工具。默认关闭时不定义新配置或符号；开启不要求同时开启事件模块。使用外置夹具时，只在相同树的独立 checkout 运行 python3 tools/apply-fixture.py tools/fixture.h，保持产品树未插桩。
- 在精确候选根运行 bash tools/host.sh <外部输出>，编译正式的 IPC/event Rust 对象；宿主 scheduler 身份为可控模型，覆盖 4,096 次授予/撤除和 32,768 条消息，外带身份错误、终结、授权与 FIFO 状态检查（C 夹具 ASan/UBSan）。
- 在两固件分别从默认与启用产品运行原版 make BUILD=<目录> QEMU_ACCEL=tcg smoke-bios/smoke-uefi。另 python3 tools/guest.py <记录目录> <bios|uefi> <外置构建目录> <live|cut> 实际走光盘 Live、QMP、PS/2 和 COM1。夹具检查普通协作 worker 携带原 RECV 必须匹配真实调用身份，错误 worker 从原 receive 和原 watch 均被拒绝；真实等待由 FIFO 消息唤醒。控制台、idle、CPU 抢占线程不得成为绑定目标，线程退出尚未 join、join 后新 worker 持旧授权均拒绝取件。普通数据无新增解释。
- 发送 API 不读取 worker 身份。退出只会使已有绑定变 stale；直到端点 owner 或授权成员按原生命周期撤销/退役或关闭，数据和事件保持原有逻辑，已入队可读层不会假称现有 worker 仍有效。绑定不是自动回收、也不会自动转移。撤销 RECV 或关闭按原约擦除待收数据、终结已绑定 read 源；事件集合本身与 owner 仍独立。旧未绑定 grants 行为不变。
- 固件/宿主测试只属于各自范围；不声明用户授权或进程通信实现。原版 smoke 的既有合成 virtio 写后复原不纳入零写盘结论；零写只来自真实 Live 的 QMP/原盘校验。

精确父与关闭为普通 PE 477,696 B、Live PE 1,020,928 B（余 10,752）；配置标志以及默认机器码/数据/PE 布局相同，跨目录仅 CodeView 与其嵌入校验和差异。启用产品 Live PE 1,022,976 B（余 8,704），外置开启夹具为 1,028,096 B（余 3,584）；原 1,031,680 B BIOS 上限未调。每种候选产物均从 ISO/USB 校验五个实际 EFI/BIOS 载荷；独立 COFF 测试证明可以不依赖 IPC_EVENTS，原版未插桩配置没有新入口。

默认/启用原版各两固件、Live 专测/裁剪各两固件全部成功，共 12 张实图。真正存活 worker 进入 parked，普通 SEND 后原等待唤醒；退出但未 join、join 后申请新 ID 的负例带旧授权均拒绝，不消费已提交数据。两固件各 5 条主要正向/负向检查及 4 条裁剪 check，QMP 原设备与 scratch 写操作和 flush 都是 0，磁盘摘要前后一致。首次宿主／原版／实际 Live 均无意外失败；预期的错误开关拒绝日志单列保存。
