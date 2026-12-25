# 3A-2 增量：时钟查询同一内核工作线程收、发

2026-12-25 UTC，主仓父提交 `578ea4973f620b15060897bf89793b70e5d8d4c7`；受验本地提交 `372118a4e5ee58356424e60f97391a3974dc526e`，代码树 `2676ea75341f76203bd9c8a342ff93d9258d8f7f`。Linux x86-64 独立容器，Debian 13.7、glibc 2.41、GCC 14.2、Rust 1.85.1、Clang/LLD 19。下面记录宿主测试和静态构建；不含客机启动、硬件、用户进程或跨进程通信验收。完整日志只留 [SHA-256 与结论](ipc-worker-send.tsv)。

先前曾在父提交 `91d2d0aa48b425426f7a978119df0b9b92e01ce2` 上得到本地候选 `e0a930722a5b7f362f02f9431515d109ab9cf15d`（树 `baf37ecfb0506c626d0f1b1a7fe175d559755d58`）。主仓另合入 ext4 诊断的条件编译修正后，将相同补丁应用到最新父提交，重新构建、重跑对照与回归。TSV 用父提交前八位区分两轮；旧镜像及初稿不作为新树的验收依据。

## 现有消费者的前后对照

保持 `IPC_RECV_WORKER` 默认关闭。开启维护查询时，只对请求的 RECV 和回复的 SEND 绑定确切存活的同一协作工作线程。旧的未绑定授权不变。事件集合的可读和可写订阅与相应收发入口共用授权检查。退出不会自动关闭旧来源或清队列；所有者仍须显式撤销、关闭或退役。已提交回复由控制台核对代次、可读来源和完成状态后用独立授权取走。

外置 `nice -n19 bash run.sh <输出目录> 0`（父提交）和 `… 1`（候选）。Rust `--edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort`，启用 os_ipc_events、os_ipc_writable、os_ipc_recv_worker、os_ipc_discovery、os_worker_events；C `gcc -std=c17 -O2 -fsanitize=undefined -fno-sanitize-recover=all`。链接实际调度器、挂起/唤醒、退出/join、IPC、事件集合、时钟、定时器及查询控制器。外部 HAL 用 glibc ucontext 切栈、受控 tick、内存分配和 IRQ 标记。只记录普通授予和存活核验调用次数，不记录身份或授权值；拒绝用例只将指定一次实际存活结果降为不可用。

两个 VT、重试策略关/开分别验证。父提交每笔普通事务有两条未绑定 SEND，准入只核验一次工作线程，订阅和接收时再核验两次；候选只保留控制台的未绑定 SEND，准入两次、工作线程运行三次。两者的正常时钟回复均与单调时钟一致。每档 2,048 笔重复事务覆盖成功、调度前取消、已挂起取消、已排队后取消和第 30 tick 超时。

- 身份、端点、事件集合分别实占 15/16、7/8、3/4 时准入失败且未启动线程。对两个 VT 单独拒绝第一、第二次绑定，返回 FAILED 后未激活线程仍处于回收期，不得复用；线程退出后才 join、退役并重新领满所有槽。无普通授权回退。父提交不存在第二次绑定，故只拒绝第一次。
- 每档父提交 2,052 次 join、2,058 次全槽复用；候选 2,054 次 join、2,060 次全槽复用。独立发送者 6 类各 256 轮，真实挂起/回收 1,536 次，腾槽恢复 512 次；挂起时关闭、撤销任一方向或退役所有者导致来源关闭唤醒 1,024 次。发送 1–64 字节普通构造数据共 12,800 条，1,536 次满队列拒绝；仅撤销或退役 SEND 后仍按序读出 6,144 条，768 次新授权不继承原绑定。

```text
PASS VT=0 unbound_SEND=1 unbound_RECV=1 admission_live=2 worker_live=3 joined=1 matched_sample=1
PASS repeated=2048 modes=sample,cancel-pre,cancel-parked,timeout-at-30,cancel-queued joins=2054 all-slots-reused=2060 switches=7388
PASS 6x256 real scheduler parks=1536 normal_resume=512 terminal_resume=1024 joins=1536 switches=6144
PASS worker_sends=12800 FIFO_bytes=1..64 full=1536 preserved_after_SEND_retire_or_revoke=6144 grant_replacements=768
```

另跑 `nice -n19 bash controller.sh <临时目录> review original-controller` 复核上一批取消回执替代与限流规则。此组未开 IPC_WRITABLE；仅 C 侧 ASan/UBSan，外部确定性 PIT 与协作调度替代物，不作真实调度依据。重试关/开各 2,048 次取消后新请求、18 组失败回滚，无法确认 join 时保持隔离。双开另验两 VT 16,384 次重试决策（冷却 2,109、整窗 1,105、扣减额度 6,628），原压力进程 10,129 次创建/回收。

## 构建

`bash stock.sh <父提交目录> <候选目录> <输出目录>` 用同版 rustc 对比 x86_64-unknown-uefi IPC 对象。短名发现关/开 × 事件关、只读、可读写三档，六组关闭工作线程绑定的对象与父提交逐字相同；开启后六组均导出两种绑定入口。

四个独立干净目录，共用上游固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。命令为 `LC_ALL=C TZ=UTC nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [配置] all check iso usb`。各档运行 surface、boot-map、tty、console、shell 五个宿主程序及 23 个脚本用例。stock 为默认，tight 为 `RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1`，clock 为 `IPC_CLOCK_QUERY=1`，both 再加 `SERVICE_RETRY_POLICY=1`。原 BIOS Live 上限 1,031,680 字节不变，产物不入仓。
