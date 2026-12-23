# S3-SHM 前置：可信内核可撤销的只读视图

源 702752a41f6e43b90c537a7771077f96473da691，树 f9bb4fd3f49d714ea5b4c9b43aa920a44f575260，父 ea77aa857602f5211e58768343f9222b5da9e0f3。工具和日期见 build/tools.log。x86-64 持久执行机、QEMU TCG，无真实磁盘、KVM、远程 CI 或发布。

原持有者为一个实际存活的协作线程显式绑定一个固定非空只读区间，每对象至多一个。票据与对象代次不重号；每次通过调度器核对实际当前线程，按值复制，旧对象写/关/转授权不接受票据，读者没有原对象拥有者权限。不改变原对象可写性，与之后覆盖同步看到当前值；已取到的副本无法追溯擦除。读者可放弃，所有者按原票据撤销；关闭自动失效，不固定页。未放弃就退出的 ID 不复用，槽仍由所有者撤销或关闭；不是退出挂钩，也不将协作线程身份混同于用户凭据。独立关闭 ANON_VIEWS 仍保留基础匿名对象，完全关闭 ANON_OBJECTS 时两者都无。缺少 NX 不开辟降级路径。没有页表更改、映射、COW、应用、IPC 权能传递、公开用户 ABI、文件/磁盘操作或默认启动行为。

## 复现

1. 精确源码干净检出，固定并经 Make SHA 检验的缓存。执行 make -j3 --jobserver-style=pipe BUILD=BUILD OPTIONS all check 和 make BUILD=BUILD OPTIONS smoke。三组 OPTIONS 为空、ANON_VIEWS=0、ANON_OBJECTS=0。tools/screens.py 从原版 stock smoke QMP 无损转码；原测试包含隔离 Virtio 盘写入并恢复的旧用例，下面专项 Live 均不执行此用例。
2. 在源树执行 bash tools/host.sh EVIDENCE。实际 Rust 和 C 物理分配器，对宿主合成物理窗口操作。宿主只替代 BSP guard/NX 和当前/存活身份；边界、错误权限、旧票据、代次不混用、满槽、撤销/放弃/退出回收和各 4096 次循环。无效裁剪组合是有意拒绝，实际结果在 build/options.log。
3. 在同一精确源码的独立检出执行 bash tools/fixture-build.sh EVIDENCE PINNED_MAKE_CACHE。只临时注入可信探针；不运行无关早期用户码。逐个执行 python3 -B tools/guest.py EVIDENCE/guest bios|uefi FIXTURE_BUILD live|view-cut|object-cut|no-nx；最后一项真实减去 CPU NX。正常路用真正内核协作线程读取跨页窗口，实际在两个调度线程切换间撤销/换发，验证修改、放弃、关闭、退出后不重用和物理页计数。测试同时保留基础匿名对象的旧读写/回收。COM1 和 PS/2 两 VT 做邻近项目回归。
4. QMP 计数覆盖只读启动介质与合成 Virtio scratch，启动及相同会话结束时无客体盘写、零 flush、媒体 SHA 不变，捕捉真实像素。解包后检查 CONTENTS.sha256、运行 python3 -B tools/audit.py。预期拒绝包括陈旧票据、别线程、越界/满槽、无 NX、裁剪及无效配置；真实首轮异常若有，记录在 failures，不伪报为通过。
