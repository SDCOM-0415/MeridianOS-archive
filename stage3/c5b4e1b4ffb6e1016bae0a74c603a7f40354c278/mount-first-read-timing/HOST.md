# 3A 挂载服务的首读截止点：宿主时序投影

2026-12-28，主仓 `c5b4e1b4ffb6e1016bae0a74c603a7f40354c278`（树 `dea91a8a7ec18969a2fc93cff9da8a4e7b64367c`）。只验证有界等待的决策和观测字段，**没有启动部署程序，没有成功的 BIND、READ 或服务就绪样本，也没有定位旧来宾延迟的根因**。不改主仓、不改时限或复核、不勾选路线图。

## 入口与适用范围

- `src/boot/installed/main.c:183–196` 的 register_issuer 不登记凭据提供方。按此版本源码搜索，`os_process_boot_credentials_v1`、`os_console_vault_v1`、`os_process_login_source_v1` 只见声明、定义或类型行，未见调用。即使启用专用终端，`protected_console.rs` 的 hold 仍先要求 vault；`installed_providers.rs` 在终端之后还要求独立凭据。只读根预检、程序摘要匹配和调度器存在都不让 init 通过这一关。另有 `src/user/logind/native.rs` 调用 `Service::open_installed(None, ...)`，不能据此认定可登录。
- `src/user/init/init.c` 的 launch 在 SPAWN 前取 5 秒绝对截止，之后对同一子项等待 READY；下一项须等前一项实际就绪。mountd 首次 READ 之前，正常启动中还没有 deviced 或 logind 的创建借用，后者的周期读让行策略不解释此次等待。
- `src/user/storage_services/service.c` 先 acquire（160 B），成功后才进入 serve，非阻塞检查停止通道，重新取 TICKS，再 observe（184 B）。两个窗口各 100 拍，不从 BIND 继承截止。下列 READ 只测试独立时序窗口，未用伪造绑定跨过入口。

## 复现

Linux x86-64 容器，Python 3.13.5、glibc ucontext、GCC 14.2.0 -O2 + UBSan / Clang 19.1.7 -Oz、rustc 1.85.1（2/z，均开启溢出检查）。纯宿主，无 QEMU、KVM、实盘、挂载、设备访问、部署封装或图形输出，不附截图。在本记录目录运行：

```sh
python3 tests/run.py /path/to/clean/MeridianOS > run.log 2>&1
sha256sum run.log
```

- 运行器校验检出版本，直接编译调度器 `scheduler.c`、`sched_policy.rs`、挂载服务 C 逻辑与观测器 `installed_mount_trace.rs`。两个普通 CPU 线程使用原调度器的 guard、调度选择、park、wake、join 和 tick 处理，栈切换用宿主 ucontext，时钟仅由用例注入。断言这些线程都不是已登记的进程。
- `tests/run.py` 按固定源码行提取 `installed_child_io.rs` 的取票、FIFO 选择、pending、错误 finish、complete_poll、revisit、唤醒及期限分支，以及 `installed_storage_broker.rs:273` 的 READ 比较。投影保留时间和队列字段，**不执行**服务授权、映射、输出地址检查或完整 Registry。没有任何真实或替代登记。两个 C 入口片段分别用空缓冲独立测试：READ 片段使用全零绑定和空轮询，只允许负答复。只读观察边界计数后固定失败（通知未知），无成功样本、无字节交付。撤回分支只模拟拒绝，不证明真实撤销。测试的普通接收者独立保留，不能据之推断撤销后的 init 存活。观测器单独选 op 1 或 2，字段只在内存比对，不生成仿真来宾日志。
- 每档 3 种排队场景 × 7 组分段 × 102 个偏移（0–101 拍），另测两个截止溢出拒绝。原先空接收早于 BIND 同轮入队，或已睡眠后等到 BIND / READ。接收者取得空答复后继续停泊，到原第 500 拍才唤醒回收。各档通过，结果相同：

```text
host-only cases=2142 injected_ticks=1071000 switches=16422 reader_parks=2136 simultaneous=714 missing=306 parked_at_or_past_end=24 overflow_reject=2 steps[1,4,5,7,8]=6,324,3,15,1794
```

## 失败分界

- 6 例在入队前已到期（step 1），其余 2,136 例实际停泊。调度器使用 `u64::MAX`，不是把 READ 的截止传给 park；24 例到达首次 pending 时，虽然已经等到或越过业务截止，两个普通线程仍在阻塞。最终均由控制台唤醒，未见丢唤醒。
- 这 24 例中，6 例走时钟前的拒绝分支，18 例得到 TIMEOUT（cause 1、step 4）。总计 306 个时钟前拒绝对照为 cause 2、step 4、post 0，无 split。**step 4 本身不能证明超时。** 调度器直接交给控制台且本轮选中时，to_turn=1 表示同拍；若先选另一张票，route 加 4，下一轮无新的停泊移交时 split 为 0/0，不能解释为零耗时。
- 3 例 READ 通过第一次 pending 时钟，**随后**在代理 READ 截止检查到期（cause 1、step 5），未触及观察边界。BIND 的内部截止是零，没有这一道 READ 检查；15 例在惰性采样返回后第二次 pending 才报到期（step 7），另 1,794 例第二次时钟通过后走失败收尾（step 8）。`TIMEOUT:0` 在 C 片段对应时钟退出码 6；真实撤销也可能在恢复用户执行前终止服务。这些计数来自刻意分布的用例，不能估算发生概率。

## 同一条路径的源码计数（非运行测量）

只计从本次操作前的 TICKS 值采到之后，沿无额外陷入、无抢占插入其他轮、无并发票、身份始终有效的直接调用链。每格为累计 **Book::current / Map::intact** 次数，不包括外部提供方内部工作、其他轮或休眠对端的 revisit。路径选择是人工逐层核对，运行器校验关键调用点并重算，未构造任何成功授权。

| 到达位置 | BIND | 首 READ |
|---|---:|---:|
| 入队前时钟，含到期返回（step 1） | 92 / 110 | 92 / 110 |
| 首 pending 时钟，含到期返回（step 4） | 115 / 137 | 138 / 163 |
| 正常将进入采样 | 138 / 164 | 161 / 190 |
| 第一次代理 READ 到期并经 finish 返回（step 5） | 不适用 | 184 / 218 |
| 第二次 pending 时钟，含到期返回（step 7） | 161 / 191 | 207 / 243 |
| 第二次代理 READ 到期并经 finish 返回（step 8） | 不适用 | 253 / 298 |
| 成功答复（step 9） | 207 / 247 | 253 / 299 |
| 服务下一次 TICKS，含 READ 后的空 STOP 轮询 | 253 / 304 | 483 / 574 |

推导：`process_init.rs:78–103` 的 inspect 取首尾 current 和 20 个 slot，`installed_children.rs:152–211` 再取一次 current_child。按 `installed_authority.rs` 的已发布、非预留任务路径，一次挂载 live 涉及 23 次 Book::current（每次持有 init 并复核终端、认证和控制通道），外加 parent 的 init 映射、mapped 和任务 held 的工作映射，共 26 次完整映射检查。入队前已有 4 次 live 与 6 次独立工作映射检查。停泊后，已绑定 READ 的 refresh 比 BIND 多一次 live；pending 的 checking 标记**在 refresh 后**，checked 时钟又在 x.check 的 live、mapped 和停泊检查之后、输出区检查之前。通过时钟后到采样前还要查输出区和再取一次 live。READ 后非阻塞停止轮询本身也走一次调度和代理，不把 step 9 当作 READY。

这解释了为何 post 或 to_check 包含大量非排队工作，但不证明哪一项耗尽了历史预算。必须保留原有逐次复核。要做真实归因，须先有独立批准的同构建交付、受保护终端和对应认证端、已发布 init 和真实服务；在同版显式观测档失败且排空后，按 op/cause/step/route/io 和时间分段比对，不能用旧预览、无输出或本宿主测试代替。仅计首读不覆盖 READY 发送、周期读、真实根卷交接或登录。

## 执行记录

仅保留合并标准输出和错误日志的 SHA-256。最后一版从独立副本重跑，两档逐字节一致。前期失败均为测试夹具编译问题，不是主仓失败。

| 轮次 | 结论 | SHA-256 |
|---|---|---|
| 1 | 夹具函数与 service.c 同名，`conflicting types for 'run'`；改名 trial | `71a68ab6f0da57bd17b4ecd891b4f38c6e64021763b4ef0e1d64bd408bd5afbe` |
| 2 | 初版时序投影两档通过，未覆盖撤回后的 finish | `055cdaa71d84c9e79abc1e69c1b055ac842c4d71ee71f0fc8968977039cdda19` |
| 3 | 补充错误 finish 时夹具借用失败，`E0596: cannot borrow g as mutable`；修正本地 guard | `599edf0ea3b0988083c11cc4f6a8676a7f2676d64588fdf9578917588f20f927` |
| 4 | 补齐错误 finish、CPU 样本与回收断言，两档通过 | `88e1fb88a0efe5579553ce38f0167037dc97ed44ab660a44158087eee9657a0f` |
| 5 | 加入源码计数，两档通过 | `5b0d4de80c03fc03a29a9dad2a16ee6c7e52657f623e897337b23bce9dd7c222` |
| 6、独立重跑 | 加入到期仍停泊及上界拒绝，两档通过 | `c8b290620a9471c9dc632aa3a0368271ec18e643415cc00a3967a336c057f9b9` |

集成侧另在独立干净源码完成双档重跑，源码条件计数、用例输出、失败阶段分布逐字节一致；合并日志 SHA-256 `c8b290620a9471c9dc632aa3a0368271ec18e643415cc00a3967a336c057f9b9`。主仓无修改；未在真实部署链上执行 BIND 或 READ。
