# 3A 真根卷：mountd 初始 BIND、首条 READ 的宿主路径核对（非来宾验收）

2026-12-27 UTC，Linux x86_64 隔离容器，rustc 1.85.1、GCC 14.2.0 -O2 + UBSan 或 Clang 19.1.7 -Oz，Rust -C panic=abort -C overflow-checks=yes，-D warnings，单一合成场景各独立进程。基线 ee69cdf2f690af7f67b302cae17445c208db7125；更新 18176b36a144b492ead4b43b65dd44172b802188（与基线相差一个提交，四个变更文件逐一核对 Git blob）。未改产品、未接入生产信任、未运行 QEMU，没有固件/屏幕/实盘测试或截图，不计路线图验收。

- 每次从原树宿主夹具运行：python3 create.py；bash run.sh gcc；python3 matrix.py gcc；再以 clang 替换 gcc。对接实际 C 用户服务/SDK、Rust native_abi、installed_child_io、storage broker、Mounted::sample 和 IPC；托管者、映射、用户门、时钟、停泊、只读盘点/验证回调、VFS 收尾为合成，单机内存 A/B 布局，无物理访问。BIND 160 字节和首条 READ 184 字节各自 TICKS+100；READY SEND 自身期限为 0 但引用首读期限。基线和更新两次各工具链均 558/558：378 成功、72 未进 sample、56 到过 sample、40 成功后 TICKS 拒绝、6 介质失败、6 撤销；全量日志逐字节相同 SHA-256 75560663d39a4e51ba4c2cff30dbd3c54b6cfc6821de3d721a182790ef33361d。
- 更新树继续：python3 rotate.py（与更新树对齐 Ticket/Grant 和 TICKS 的 sampled 通知）；bash ctx.sh gcc；python3 rotate_matrix.py gcc；再换 clang。将模拟停泊改为原 scheduler.c、sched_policy.rs、park/wake/guard/dispatch 和有限父端接收，ucontext 替代架构上下文切换、显式调用原 os_scheduler_tick_v1 模拟中断，非真实 IRQ、用户门或时延。父端仅使用真实 parent_io 发起 READY/STOP，不是完整 init。各 896/896：672 成功，48 admission 拒绝、80 已排队但未采样、56 已到过采样、40 在后续 TICKS 到期。两档 SHA-256 5f00ae7a078590ce1eef695e423ba0887798a6787a4627280e0cb78e0d0cae1f。
- 独立测试：bash vio.sh gcc；bash vio.sh clang。基线及更新间 virtio_blk.c 未变。原 C request，桩 PCI、PIO、DMA 和合成 used/avail 环，含 16 位回卷、1/8/64 扇区、所有合成外设均为 RAM；反汇编本测试对象不含实际 I/O 指令。每档 630/630：405 成功、45 入队前拒绝、180 通知后拒绝，零写入/刷新请求获放行。两档 SHA-256 1a49a1e14bd938b59bc25fa07ad3c4cc93dfb5932fc6267f7a6ca0ab2b8b4d14。
- 另一组独立宿主计数（含 active 入口，非本组 ucontext 时延）：ROLE=M 或 D，CASES='900 901 902 903' bash qa/check first-<role> <base|new>-<gcc|clang>。A/B 共 64/64，16 份日志按 LC_ALL=C 文件名拼接 SHA-256 85ab1f2dce3dde3ad224fbb943f6ed3a83a3002665e2d5c36b4e8d63781055b0。已 BIND 且 init 已停泊，挂载角色首次 pending 到限时含 active 和 revisit 共 120 次 Source.slot；差一拍成功 220 次。数量不等同耗时。

## 关键对照及边界

- 只有首条 184 字节观察的 READ、reply TIMEOUT、第一次 pending 拒绝才表示该观察未进入 Mounted::sample；160 字节 BIND 本身会有独立采样。首次 pending 通过后，在第一次 Registry.check 仍可到限且没有样本。单一错误码不说明是第几轮读。
- init 占用有限 READY 原停泊。初次 184 字节 READ 已填私有 slot、真正 park 之前在 worker guard 内加入 100 个合成 tick，与 park 之后、首次 poll 前在 console 加入 100 个合成 tick，均得到 status=11/退出 7、park=1、sample=0、抢占次数 0，差异是 worker/console 计费分别 100/0 和 0/100。若在进入调用前无 guard 加 100 个 tick 则 50 次普通轮转、尚无 slot。上述仅证明存在多种同外观路径，非现场归因。当前席位的直接下一位是控制台，未发现强制等待整轮的证据。
- 原驱动 avail 发布、NOTIFY、起始时钟的先后顺序固定。合成 map 或 unmap 多花 150 ticks 均可测得等待 0；合成 used 在第 199 tick 变更能完成，第 200 tick 才在旧值分支中变更则超时。服务的 100 tick 与驱动的 200 tick 不是同一个起点。仅成功读的跨度为 0 不能反证未 NOTIFY。两组夹具独立，不声称真实硬盘、完整控制台、凭据或启动时序通过。

## 前置失败记录

全部属于临时夹具，没改系统结论：初版私有 Rust State 可见性/缺少 jobs/告警作错，修正适配器后编译通过（失败完整日志 SHA-256 447077a4a8e699aa60c5a484d88e1738ff4cf61fd6794e22c1f659ef5b5797d8）。初版反汇编检查误中链接器启动代码 _start 的 hlt，改为直接检查本夹具对象（838aa43d0ef028f560a7ba95549a64a1bfacc916870f37ce2e61fcc15cb43dcf）；第二次错误地预期超时事务仍会调用 unmap，断言失败（9e2ccd02c658d3d10475ec1b241cd916144a3d6709b91c81e81099e74050f26b），改正夹具预期，产品保持隔离失败队列不回收映射。
