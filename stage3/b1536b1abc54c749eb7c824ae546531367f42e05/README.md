# S3-SHM：按确切票据回收已退出的内核读者

源 3e0dace0c081b06b4a5f9fd21461c3153bb6b00c，树 57ffc026b9eade7bd5b1f2348306968b4778a01a，父 702752a41f6e43b90c537a7771077f96473da691。日期、固定工具和版本见 build/tools.log。本地持久机 x86-64、QEMU TCG，无遮盖首次数据、无真实磁盘/KVM/真机/远程 CI。

此次只新增显式所有者回收同一对象、同一票据。调度查询使用已颁发而不可复用的原线程 ID，即使已经 join 也可对确实退休的已发 ID 回收；尚未 join 的 EXITED 同样可回收。Ready、park、sleep、join 等未退出状态仍保留视图，返回 BUSY；未颁发和未知 ID 不能当作退出。核对和撤票在同一个 BSP guard 内，不调度、不碰物理分配、对象逻辑尺寸或字节；没有自动退出回调或自动重授，原显式撤销/关闭和数据擦除不变。未新增映射、跨进程、IPC 传递、COW、系统调用或磁盘/设备路径；不宣布整个 S3-SHM 交付。

## 复现

1. 精确树干净检出，放置 Make 的固定缓存并由 Make 验 SHA。分别以默认、ANON_VIEWS=0、ANON_OBJECTS=0 运行 make -j3 --jobserver-style=pipe BUILD=BUILD OPTIONS all check 和 make BUILD=BUILD OPTIONS smoke。tools/screens.py 保存原版 QMP 的无损像素。原 smoke 中既有隔离 Virtio 写入/恢复不变；专项 Live 无此写测。
2. 在源树运行 bash tools/host.sh EVIDENCE。实际 Rust 匿名对象与 C 物理内存运行在宿主合成 RAM，调度 ID/guard/NX 钩子在宿主替代。4096 次活读者拒绝、精确同所有者票据检查、旧票据与新视图隔离、基础匿名回收和错误边界。尝试不兼容配置的预期拒绝记录在 build/options.log。
3. 在同源独立工作树执行 bash tools/fixture-build.sh EVIDENCE PINNED_MAKE_CACHE。只临时纳入可信内核夹具，不产生用户入口或执行文件。每个固件用 python3 -B tools/guest.py EVIDENCE/guest bios|uefi FIXTURE_BUILD live|view-cut|object-cut|no-nx；no-nx 设置 QEMU qemu64,-nx。成功用真正旧线程和接替线程，观测 Ready、PARKED、SLEEPING 均不能回收，EXITED 未 join 和已 join 均可回收，不误伤新视图，保留原有内容并退还页数。Live COM1/PS2 越过夹具观察到正常系统命令；QMP 启动介质与合成测试盘全流程零客体写入/flush 且 SHA 不变。
4. 对完整包执行 sha256sum -c CONTENTS.sha256 和 python3 -B tools/audit.py。预期拒绝属于实际负用例；若出现意外失败，原始记录保存在 failures/，不计作通过。
