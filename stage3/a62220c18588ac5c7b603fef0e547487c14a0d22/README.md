# Meridian OS S3-EVENT：显式一次性定时器事件来源
- 2026-12-23 UTC。基线本地 `118510655472d089717d3defc51af464f45e9e16` / tree `95e337637e97348202cc28a79cd5e0049087b8bd`。
- 冻结候选 `7552cf38ce8540ca5f4ce56bd14adf3b41c9d75e` / tree `6b3368d1e46d41965ccd5d04287a1bd265d95b26`。
- 可信内核显式把已存在的单次单调 PIT 定时器绑定到事件集合。原服务线程中运行正式适配器；它提交可读电平而非等待超时/完成记录。没有启动自动接线、额外服务、用户 ABI 或全量 S3-EVENT。

## 行为与验收
- 绑定时同时占现有定时器待发槽和事件来源槽，按绝对单调 ns 传给既有 PIT 定时器，等待截止仍使用绝对 PIT tick。过去的绑定仍异步；等超时不取消定时器。回调发布 READABLE 并尝试唤醒，通过原事件 poll/wait 观察，不进完成 FIFO（即使满队列，也不影响任何未读条目）。来源只属于适配器；普通生产者不能代写。所有者读取一次到期后释放来源；未到期返回 EMPTY，重复取读/已移除返回 STALE。取消用现有移除或关闭；移除单个来源不取消正在等待其他来源的线程。
- 槽满/底层定时器队列满、错误所有者和不可表示截止只拒绝此次绑定，不留半初始化状态。取消已派发回调时不能提前释放其 owner，本适配器传入开机期有效的静态身份而非来源槽地址；回调凭底层不复用的标记只查当前绑定，已解除或复用的槽不能被旧回调更新。注册时用现有可嵌套抢占保护涵盖绑定发布，防止回调看到半状态。
- 宿主 9 组：C 测试边界开 ASan/UBSan，使用两个实际 Rust 产物（新事件集合和原有 timer），受控时钟/轮转模型复现“底层已经 pin、回调尚未进入”与清理、复用的交错，验证旧回调不会发布。这个交错是宿主模型注入，不等同于在 SeaBIOS/OVMF 强制插入生产抢占时机。测试也覆盖底层/来源容量、无效时钟和不同 owner、FIFO 饱和、取读清除、过期与定时器就绪分离。
- 干净默认 `make all check iso`、裁剪 `make all check` 两路各 23 个固定脚本测试和适用宿主自测；存档工具固定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 并由 Make 校验。默认 stock smoke 双固件通过，stock 的受控写回与独立故意 #UD 冒烟用例单列。可选 `EVENT_SETS=0` 无新适配器链接但既有 timer 仍在，另验证非法值被 Make 拒绝。实际验证夹具与产品 `event_set`、`timer` 的 COFF 对象完全相同。
- SeaBIOS/VBE 与 OVMF/GOP 的真实 QEMU Live 各 12 项、裁剪各 4 项通过。实际双固件在真实 worker/PIT 上验证独立的等待截止、正式回调带来的可读唤醒、收取一次、关旧集合后新代次独立、满表拒绝和资源回收，然后真实 COM1 和 PS/2 测试 TTY。夹具未实现或注入任何到期发布回调；只有产品适配器为真定时器报告就绪。用于容量压力的普通定时器夹具回调不应也未被调用。
- QEMU TCG x86-64 Q35、一核、256 MiB、无网卡，1024×768 SeaBIOS/VBE 和 1280×800 OVMF/GOP。Live ISO 只读，另附独立可丢弃合成测试盘；两介质 QMP 写入字节、写操作、flush 均零，运行前后 SHA-256 相同。OVMF 变量是隔离临时副本，未触及真实盘。宿主与各固件首次正式运行均通过，无意外失败；预期的错误状态及非法构建选项已留证。未验证真机、KVM/SMP、用户态 ABI、文件/PTY/IPC 自动接线或全量 S3-EVENT。

## 复现
`E` 指向解包的证据，`RUN` 是新的外置证据输出目录（`mkdir -p "$RUN"/{build,host,guest}`），`CACHE` 为前述 Make 验证的固定工具缓存；工具和固件校验值见 `build/tools.log`。每次只启一个 QEMU。

```sh
# 冻结候选的干净工作树
bash "$E/tools/build.sh" "$RUN" "$CACHE"
bash "$E/tools/host.sh" "$RUN/host"
# 另一个同树的可丢弃工作树，只用于验证
bash "$E/tools/fixture-build.sh" "$RUN" "$CACHE"
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build" live
done
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build/cut" cut
done
```

从归档目录运行 `sha256sum -c CONTENTS.sha256` 与 `python3 -B tools/audit.py`。代表图 `guest/{bios,uefi}-live-event-timer-done.png` 为 QMP 实际画面，PNG 无损保存。包不含镜像、磁盘、工具缓存或凭据。
