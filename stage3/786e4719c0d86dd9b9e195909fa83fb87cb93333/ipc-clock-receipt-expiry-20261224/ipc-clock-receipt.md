# 3A：维护终端时钟查询回执的过期顺序

公开源码 [Meridian OS 786e471](https://github.com/KSL-SERVER/MeridianOS/commit/786e4719c0d86dd9b9e195909fa83fb87cb93333) 与本地候选的 Git 树完全一致。

2026-12-24 UTC，Linux x86-64 独立容器。复现基线为主仓 `07725875d1072a864ebfc6e63cea8c4cf46efbd3` 的同树检出 `15f88de7b4f9ea2431f9467b7c57e134c093cef6`（树 `5f1ed969e725536c401ec1ef9f088060ba36462e`）。验证候选 `cc370b6f6f8ff5d26327761b6b0fe315193be331`，树 `04be2c8bed5a4b0d21ba279c51b0a70678f59e0c`。仅限默认关闭的 `IPC_CLOCK_QUERY=1`；不代表所有 3A、用户态 IPC 或高精度定时验收。

## 失败复现与修复

- `main.c` 每轮先轮询前台 VT。原 `ipc_clock.c` 在校验回执是否到期前先跳过非发起 VT，因此另一 VT 在期限处先执行 `ipc-clock begin` 仍收到占用提示。发起 VT 同 tick 轮询后立即重试即可成功。若原 VT 先轮询，再跨过期边界执行 `cancel`，旧版也会误报取消。
- 18:08:04–07 仓外 `nice -n19 bash run.sh <基线>`，重试关、开两组均出现 `other-first-3000=other-vt 3001=other-vt owner-first-3000=pending`、`owner-cancel-cross=cancelled`。每组 8/8 个目标观察失败，两个检查程序分别退出 1，未向另一 VT 交出样本。夹具外层仅收集两次返回码。
- 修复只在有效控制台上下文中清除工作线程、FIFO 和事件集合均已回收的 READY 回执，比较为 `os_ticks() >= receipt_deadline`。不消费未过期回执、不替其他 VT 推进活动请求，不触发自动重试。时钟源、单次定时器、事件等待、授权和调度均未改动。
- 18:09:32–38 用改动后的控制器重跑相同夹具，两组均 0/8 残留错报。以 `bash obj.sh base src` 仅编译控制器目标并用 `llvm-size -A` 对照：关闭重试时 .text 2,780 → 2,801 B，开启时 3,094 → 3,115 B。18:11:09–16 在提交前复核，18:11:42–50 对冻结干净检出再次复核。两次产品代码与夹具一致，下列计数只计冻结一次。

## 宿主精确时序

仓外 `nice -n19 bash verified/run.sh <冻结检出>`，Rust 1.85.1 实链 clock、timer、event_set、ipc 与可选 service_retry；GCC 14.2 编译生产控制器与夹具，C 开 ASan/UBSan，未开泄漏检查，Rust 未插桩。协作调度和计数器为可控宿主替身，边界专项按 PIT 1,193,182/11,932 计算；没有修改客机时钟。

- 两种重试配置分别通过：原 8 个错报消失；另 336 组回执、14 组活动请求。两 VT 轮流发起，样本、已取消、超时三种回执；发起者先轮询、另一端先轮询、命令跨 tick 和直接调用；分别看保留 2,999、3,000、3,001 tick 后的操作结果。到期前只检另一端发起自己的新请求被拒，不取对方有效回执；原端仍可取一次或取消样本。到期后双方状态为空且不携带样本，重复取仍为空；新请求返回自己的新样本。另测请求经过 29/30/31 tick 的取回和取消，以及工作线程挂起时取消不先提交请求。
- 每种配置的专项共 446 次启动、挂起、回收，686 轮全部 16 个 IPC 身份、8 个端点、4 个事件集合重取归还，未见残留定时器。原双 VT 手动重试模型另过 16,384 次决策，冷却限制 2,109，窗口限制 1,105，消耗重试额度 6,628 次。单开时钟的对照保持失败后可立即再试。

## 构建与容量

18:12:57–18:15:10，Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、xorriso 1.5.6。四份干净检出串行执行 `nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 <选项> tools` 核验固定缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，再将 tools 换成下表目标。每组 check 含五个原生测试和 23 个 Python 用例。layout 表示实际目标 `build/live/bios-kernel.inc`，不代表打包或启动。BIOS 上限仍为 1,031,680 B。

|配置|通过目标|普通 PE / B|Live PE / B|余量 / B|
|---|---|---:|---:|---:|
|默认|all check iso usb|476,160|1,017,344|14,336|
|仅 IPC_CLOCK_QUERY=1|all check iso usb|480,768|1,027,072|4,608|
|IPC_CLOCK_QUERY=1 SERVICE_RETRY_POLICY=1|all check layout|479,232|1,023,488|8,192|
|仅 SERVICE_RETRY_POLICY=1|layout|478,208|1,022,464|9,216|

仅两组开启查询的映射表含控制器。日志、仓外夹具和实帧按本页结论和 `ipc-clock-receipt-sha256.tsv`核对；不归档原始日志、ISO、USB、对象或临时包。

## 双固件原样 Live ISO

两台按 SeaBIOS、OVMF 顺序独占运行，无补跑。仓外 `bash guest.sh check` 核对 SHA-256 和命令参数，在窗口核准且传入预检摘要后 `bash guest.sh run`。Q35 TCG，1 vCPU，256 MiB，关闭网络。启动上述仅开时钟查询的 ISO（`e0075c9095fac5826952ab22ef2ae2a5cf4b8304c372476ba103060145c7552c`），只读 CD 和 2 MiB 合成只读 Virtio，UEFI 仅使用私有变量副本。无真盘，不插入客机代码，不改时钟。

|固件（UTC）|首、末 tick|VT1 回收后读数 / VT2 拒绝后读数 / 到期后读数|自回收后读数起经过|三次工作线程回复（ns）|CD 读取 / B|
|---|---|---|---:|---|---:|
|SeaBIOS（18:16:07–18:16:45）|18 → 3593|314 / 357 / 3317|3,003 tick|710010710、33410504013、35080529206|1,054,720|
|OVMF（18:16:45–18:17:27）|15 → 3593|314 / 357 / 3320|3,006 tick|750011314、33440504466、35120529810|1,181,696|

- 通过真实 Shell 的 COM1 和 PS/2 Alt+F2、串口 `Ctrl+] 1` 切换。两机各两次见 `IPC clock: another VT owns the query.`：第一次返回 VT1 仍能取一次原值；由 VT1 另起请求，取消后状态为 cancelled 再为 idle。第三次请求留待自然到期，VT2 先被拒，等待后再发起，结果依次为 pending、自己的 worker reply、idle。切回原 VT 无旧值，还可再发起。每机最后 `ps` 仅 console 与 idle，`SCHED cooperative reclaimed=5`。三次回复单调递增且分别落在真实 PIT 读数范围内。
- 核对两张 QMP 实际 PNG：VBE 1024×768、GOP 1280×800，均见两次拒绝、延后重新提交和领取、重复查询与取消均 idle。每张在切回 VT1 前截取，此时已回收 4 次；第 5 次由串口记录。两台 `query-blockstats` 记录中 CD 和合成盘的写字节、写操作及 flush 始终为 0，介质前后 SHA-256 保持一致。预期只读合成盘降级为 RAMFS，无读操作。不计为块设备读写通过。两机退出后已复核无 QEMU 进程且独占锁已释放。
- 客机验证正常等待到期和再用，无法从轮询输出断定正好在第 3,000 tick 哪个 VT 先访问；精确仲裁只由宿主验证。未测默认 ISO 启动、USB 启动、双开重试启动、普通镜像 smoke、真机、KVM 或长时负载。
