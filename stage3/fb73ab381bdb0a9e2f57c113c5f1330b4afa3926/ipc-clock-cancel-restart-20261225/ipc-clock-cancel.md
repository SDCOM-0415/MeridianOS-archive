# 3A：时钟查询取消后的显式再请求

2026-12-25 UTC。主仓 `fb73ab381bdb0a9e2f57c113c5f1330b4afa3926`，父提交 `bb0c11b3c0b3ca684acbd5f8145e6df671c1fa3e`，候选源树 `d434a710dafaa80b4a6da853124c8cea382a280c`。Linux x86-64 独立容器，Rust 1.85.1、Clang/LLD 19、GCC 14.2，固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。此项仅针对原有可选的内核时钟查询控制器，不启动或监督用户进程。

## 复现与结果

下述对照为宿主直接调用控制器，非客机命令回显。单开 `IPC_CLOCK_QUERY=1`，或再开 `SERVICE_RETRY_POLICY=1`：原版两个 VT 各在工作线程调度前、停放中、样本就绪后完成取消和资源回收。此时原 VT 的 `begin → cancel → begin` 仍返回 `BUSY`，必须先 `status` 取走无值取消回执或等待过期。新版本六组均可直接发起下一次查询。只取回新工作线程对应的新时间样本，再取为空。

- 仅当 `READY`、同一 VT、`OS_IPC_CLOCK_CANCELLED` 三者同时满足，新的显式 `begin` 才可取代旧回执。旧请求仍在途、工作线程未回收、收尾不确定，或有待取样本、超时、失败时，一律不取代。另一 VT 无法取走、取消或替换。
- 计时和次数检查拒绝时保留原回执。额度沿用原策略，先消费获准的重试建议再申请资源。事件集合、FIFO、收发绑定、工作线程和需要的启动确认全部成功后，进入 ACTIVE 才提交替换。尚未准入时失败，须先关闭资源、回收工作线程并退役标识，再按原规则记失败；若旧取消回执尚在期限内则恢复。无法确认回收的留在隔离态，不能借替换复用。
- 原取消回执截止时间仍以第一次完整回收时刻起算 3,000 个 PIT tick，不从后来的取消或失败重算。第 2,999 tick 仍可取，第 3,000 tick 过期。配额按各 VT 独立滚动，取消不退款。

## 宿主验证

`nice -n19 bash controller.sh <work> base host0` 对照，候选 `review host1` 与扩展 `review host2`。C 端 ASan/UBSan、Rust 真实对象；链接生产时钟查询、IPC、事件集合、时钟、定时器与可选重试策略。只在外部用确定性 PIT 和调度器代替物提供 tick、协作线程上下文与拒绝条件，未替代 IPC 消息、授权、定时器或建议判定。未执行内核态特权操作。

- 最终每种配置 2,048 次重复替换；18 项失败回滚矩阵为两个 VT × 线程额度不足、真实事件槽不足、工作线程绑定前调度器拒绝 × 原回执年龄 20、2,999、3,000 tick。另查未回收期间拒绝复用、join 无法确认时仍隔离、时钟截止拒绝、待取样本与错误不丢失。正常主进程单开 8,339/8,339 次创建/回收；双开 8,357/8,357。隔离测试独立进程，不把刻意拒绝 join 算成成功回收。
- 双开另验连续三次计费重试后取消、失败、重新申请，以及第 2,999/3,000 tick 的同一滚动窗口边界和回拨拒绝。既有独立模型 16,384 次两 VT 决策，冷却 2,109、整窗 1,105、扣额 6,628；既有压力主进程 10,129/10,129 次创建/回收、16,474 次重新领用并归还全套事件槽，无待执行定时器。
- 同步独立核对 `service_order` 原先的运行级停止重试：同一 run 的重试仅面向当下阻塞项，不携带某次失败的票据，因此不能区分迟到的同运行重试。旧 report 和跨 run 重试会被拒绝。当前尚无内建调用该停止重试的服务，未引入新 ABI 或修改该接口。

## 构建

`LC_ALL=C TZ=UTC nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`，各用独立干净目录；5 个原生测试和 23 个脚本用例通过。紧凑版为 `RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1`；单开、双开如上。产物大小及记录摘要见同目录 TSV。未调整 BIOS Live 上限，未裁功能。这些宿主验证不证明真实调度时序或客机故障注入。

## 客机复核

04:21:20–04:21:29 UTC，独占 QEMU Q35 TCG、单核 256 MiB。只运行同开 `IPC_CLOCK_QUERY=1 SERVICE_RETRY_POLICY=1` 的原始只读 Live ISO，`-nic none`、无硬盘，OVMF 变量使用临时副本。SeaBIOS 与 OVMF 均通过维护 TTY 上的 `version`，随后 `ipc-clock begin → cancel → begin` 不插入 `status`；两次均在 0.6 秒内完成并返回 `pending → cancelled → pending`。之后 `status` 分别一次返回 770011615、740011163 ns 的 worker 回复，再次读取为 idle。另一轮 `begin → cancel → status → status` 仍返回 pending、cancelled、cancelled、idle。两张真实 framebuffer PNG 经人工核对；不入仓，只存摘要。两台均用原 `shutdown` 分别经 ACPI S5 和 UEFI ResetSystem 正常结束，退出码 0，未出现回退。光盘摘要不变，读计数正常、零写零 flush。

默认和紧凑（未启用查询）分别与父版逐字节比较普通及 Live PE 和 PDB、BIOS 镜像、ISO、USB，各 7 项相同。单开通过构建及宿主专项，本轮未启动；两 VT 归属、收尾故障及配额仅宿主覆盖。未进行客机故障注入、实机或用户进程测试。
