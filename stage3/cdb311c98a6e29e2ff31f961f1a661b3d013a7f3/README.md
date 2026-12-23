# Meridian OS 3A-2: 可选可信 IPC 发送就绪

本地源码、树、正式父见 source.txt。运行记录为容器内固定 Clang/LLD 19.1.7、Rust 1.85.1、QEMU 10.0.13 TCG，SeaBIOS、OVMF。启用参数 IPC_WRITABLE=1，默认完全关闭。

- tools/build.sh <外部构建目录> <现有固定工具缓存> [IPC_WRITABLE=1] 运行干净 all/check/iso/usb，并由 Make 核验工具文件。只在分开的冻结树加 tools/apply-fixture.py <fixture.h>，不提交测试。本地证据只保留日志、图片和外置夹具。
- 宿主在精确源码执行 bash tools/host.sh <外部输出>，用正式 Rust 源码和 C 夹具覆盖 32,768 次确定性 FIFO 与可写电平对照，另外验证缺接收权、错误身份、满来源表、失效/退役、独立读来源、关端点与类型检查。ASan/UBSan 检查宿主 C 夹具。
- 原版默认与启用产品各实际顺序运行 smoke-bios 和 smoke-uefi，测试全程正常内核行为。专测用 tools/guest.py <记录> <bios|uefi> <外置夹具构建> <live|cut>，以 QMP 观察 Live 光盘与合成临时盘，截取实图并比较写/flush 计数和介质哈希。只以本证据日志记载实际范围。
- 发送只代表当前容量，不预留、不调用发送、不赋接收授权；取消/截止不消费消息。SEND 撤销或退役保留已提交数据；RECV 撤销或退役沿用原清空行为。任何一端授权退场或端点关闭均终结旧写源。同来源生命周期、截止和取消均通过现有 BSP 保护与事件集合。
- 不包含用户 ABI、跨进程或默认配置变动；无真实磁盘、更改启动/执行链或 3B；不把合成来宾数据验证表述为完整 S3-IPC。

四项 Live 夹具（SeaBIOS/OVMF 各开、关）均通过：启用观察真实 parked worker、实际接收后恢复可写、满队列取消与超时不消费、撤 SEND 终结而已提交消息仍按 FIFO 可读；关闭继续观察旧 IPC 读就绪及终结。九项来宾检查/固件，包含 COM1、PS/2 普通 TTY 恢复和干净关机。QMP 的 guest 写/flush 为 0，Live ISO、测试盘全盘摘要前后相同。四项原版 smoke 也通过；原版既有测试故意读写并恢复合成 virtio scratch，零写结论仅适用于独立 Live 夹具。共 12 张实际截屏。

精确正式父与默认关闭产品均为 Live PE 1,020,928 B，余 10,752 B，普通 PE 同为 477,696 B。默认配置文件逐字节相同，PE 节布局及代码一致，跨构建只有 CodeView 标识符和外层嵌入校验和差异。开启产品为 1,022,976 B，余 8,704 B；启用外置夹具为 1,031,168 B，余 512 B。ISO/USB 的实际普通 EFI、El Torito EFI 和 BIOS 载荷均匹配对应的 Live PE，未改上限。首个 Git 只读取件 503、预期的不支持配置拒绝随档保留；首轮功能/构建均通过。
