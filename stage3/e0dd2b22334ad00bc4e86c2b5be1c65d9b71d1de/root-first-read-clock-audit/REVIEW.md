# 根卷首读：PIT、Virtio 轮询与服务时限源码复核

2027-01-02（UTC+8）。基线：主仓 `e0dd2b22334ad00bc4e86c2b5be1c65d9b71d1de`。**静态复核，不是新一轮 QEMU 或宿主测试**。未修改主仓，不放宽时限，不修改部署授权。

1. [PIT 设置](https://github.com/KSL-SERVER/MeridianOS/blob/e0dd2b22334ad00bc4e86c2b5be1c65d9b71d1de/src/arch/x86_64/clock.c#L63-L79)为名义 100 Hz。PIT 的[确认分派与单计数](https://github.com/KSL-SERVER/MeridianOS/blob/e0dd2b22334ad00bc4e86c2b5be1c65d9b71d1de/src/arch/x86_64/interrupts.c#L307-L369)每次处理 IRQ0 增加一拍；调度统计不回写该计数。挂载服务 TICKS、存储代理两次留验、Virtio 等待使用同一个 `os_ticks()`。未发现两处时标单位不同或该路径把同一 IRQ 累加两次。
2. [存储代理](https://github.com/KSL-SERVER/MeridianOS/blob/e0dd2b22334ad00bc4e86c2b5be1c65d9b71d1de/src/kernel/installed_storage_broker.rs#L344-L405)在同步采样前放开抢占保护，之后重取并复核原请求。[Virtio](https://github.com/KSL-SERVER/MeridianOS/blob/e0dd2b22334ad00bc4e86c2b5be1c65d9b71d1de/src/arch/x86_64/virtio_blk.c#L450-L472)为轮询完成；不使用设备完成中断不等于关 PIT。等待保护从写 NOTIFY 返回后计 200 拍，只包单笔等待；挂载首读原时限为 100 拍，从用户态发起前算，覆盖队列、授权、整次介质复核和回复前后的检查。即使所有设备请求成功、驱动未报设备超时，服务仍可因总时限到期而拒绝。无驱动超时行不能排除 I/O 贡献。
3. 当前安装档的[控制台初始化](https://github.com/KSL-SERVER/MeridianOS/blob/e0dd2b22334ad00bc4e86c2b5be1c65d9b71d1de/src/kernel/scheduler.c#L539-L551)使用优先级 0；[时间片策略](https://github.com/KSL-SERVER/MeridianOS/blob/e0dd2b22334ad00bc4e86c2b5be1c65d9b71d1de/src/kernel/sched_policy.rs#L65-L94)此档不会由 PIT 或保护释放触发派发。Virtio 同步轮询也不主动让出。由此排除**这一构建、这段控制台轮询中**的 PIT 抢占换出这个解释，不排除停泊到选中前的等待、IRQ 处理或虚拟机宿主暂停。不能用调度器按线程计的 PIT 归属当作纯 CPU 执行时间。

下一份有判别力的证据应来自同版获准部署的同一次启动，结合现有 `mount pending`、`mount sample split` 与 `mount replies` 判读是否在介质复核结束前已经到期。若复核前就耗尽，用同次启动的队列与采样读数继续拆分，不因单笔驱动无超时日志而排除存储。现有只读合成盘不提供这份证据；真实首读、服务启动、登录提示均未验收。
