# 挂载首读与 READY 的原期限：宿主调用链回归

2026-12-29。主仓 `dea1489d2a4c23db646de3f2ef76b700d24e5eec`，树 `83894771292a8756110d98cc18e24211f9c0253a`。Debian 13 x86-64 隔离容器，Python 3.13.5、Rust 1.85.1、OpenSSL 3.5.10、GCC 14.2.0 和 Clang 19.1.7。宿主进程，无 KVM、QEMU、固件、硬盘或截图，不是已安装系统、真实登录或旧来宾超时的根因验收。

## 范围

- 每例单独启动一个 Linux 测试进程。用正式 D-028 准备函数构造入口块，调用以 `MRD_STORAGE_ELF=1` 编译的正式 `mrd_storage_entry_v1`、`service.c`、`mountd.c`。不使用允许直接传入 Binding 的宿主核心入口。模拟系统调用入口转交正式解码器、`installed_child_io.rs` 的 dispatch/exchange/poll/pending/finish、`Registry::step`、`Mounted::sample`、选择器、ext4 探测与 RECHECK、`ipc.rs` 的真实单向 FIFO；收件和停止经原 parent_io。检查入队时父端就绪位仍为零，实际收取后才变为 1。
- 模拟的是运行中的进程身份与视图租约、调度器/守卫、用户地址、时钟、磁盘清单及分区 I/O、通知来源；不是正式启动授权。宿主直接调用 C 代码而非执行 ELF。哈希用 OpenSSL；未运行 GPT/PCI/DMA/Virtio、真实设备传输或控制台。两个编译组合分别为 GCC O2 + UBSan（错误即停）配 Rust O2、Clang Oz 配 Rust O0。
- 固定输入为无系统文件、无账户的有限 ext4 分配块片段，A 仅 ROOT，B 加同盘 HOME。每例验证 ROOT 正式 PREPARE 确因不具备完整系统树而不能成功；然后在独立测试对象中用原分配遍历函数重新建立局部页摘要，用于 RECHECK。不复用失败的 PREPARE 输出、不修改生产判定、不签发部署、不发布 VFS 或任务。启用授权配置，原生产登记表只登记现有进程回调，不发布全局视图，测试前后 epoch 均为零，原生产入口均不能执行此测试请求。独立测试对象不是安全审查、实盘授权或介质证明。
- 首读通知窗口无硬件通知来源，`io=6/5` 只表示采样成功/失败且通知状态不可判定。以下拍数为**人为构造的逻辑时钟**，不是实测耗时。计数只包括分区块回调，不含真实 GPT，故不可直接当作 Virtio 命令数。

## 结果

17 例 × 2 布局 × 2 读法 × 2 编译组合，共 136/136 符合断言。20 次交付 READY 后正常 STOP，116 次按预期失败或拒绝（退出码 6 有 62 次，7 有 16 次，9 有 8 次，11 有 30 次）。其中每次成功都观察到 BIND、首次 READ、READY SEND、父端 RECV 四次独立采样，单次 A 为 294 个 4 KiB 页、逐块/批读 294/64 次回调，B 为 581 页、581/123 次回调。未改变各次的原核对条件。

```text
case             exit  copies  enqueue/receipt   first mount (op cause step route io spent pre post)
bind-timeout       6      0        0/0             1 1 7 1 6 1 1 1
blocked-early      6      0        0/0             2 1 1 0 0 7 0 0
first-pending      6      0        0/0             2 1 4 1 0 1 1 7
first-check        6      0        0/0             2 1 5 1 0 1 1 2
second-pending     6      0        0/0             2 1 7 1 6 1 1 2
second-check       6      0        0/0             2 1 8 1 6 1 1 2
after-read         6      1        0/0             2 3 9 1 6 1 1 2
send-before       11      1        0/0             absent
send-during       11      1        0/0             absent
read-revoke        7      0        0/0             2 2 7 1 6 1 1 2
read-io            7      0        0/0             2 2 8 1 5 1 1 2
send-io           11      1        0/0             absent
recv-io            9      1        1/0             absent
margin             0      1        1/1             absent
normal             0      1        1/1             absent
```

- `copies` 仅指向挂载服务交付的 184 B 观察，不计 BIND。首轮和第二轮 pending 及其后的代理时钟分别定位到 4、7 及 5、8 步；收到完整观察后下一次 TICKS 也可能已到期。上述首读分段（非零 post）另断言为 `mount split 1 <post>`，即测试调度模型中直接交给控制台。
- `margin` 在首读起算后第 99 拍成功入队，父端再经独立 20 拍介质复核后收取（仍在父端自身截止内）。`send-before` 与 `send-during` 恰在第 100 拍分别在发送前或发送复核后失败，均不入队。READ 成功不能推论 READY。若父端收取时读失败，曾入队也不代表交付，父端就绪位仍是 0。
- 两个敏感性对照均维持读取前调度 4 拍、发送前 1 拍。每次交换单独计数，每 6 个单位消耗 1 拍，不满 6 个单位的尾数舍弃。按回调次数计费时 A 逐块为 4+49+1+49=103（已读、发送失败），B 逐块为 4+96=100（第二次 pending，未交付）；批读 A/B 分别在 25/45 拍入队并随后收取。若按 4 KiB 页数计费，批读与逐块结果一样，均失败。仅证明**减少回调可以改善按请求计费的情况，但不能消除逐页成本**。没有为任何真实来宾标定成本，未证明磁盘、校验或调度哪项是原故障瓶颈。

## 复跑

在当前提交的干净主仓根目录，以正常的同版五程序为输入。T 指本记录的测试脚本所在绝对目录，W 为尚不存在的新建临时目录路径。脚本仅在临时副本追加独立宿主测试访问点，不改仓库。

```sh
make -j4 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 \
  INSTALLED_AUTHORITY=1 INSTALLED_MOUNT_TRACE=1 installed-root-programs
bash "$T/check.sh" "$W"
```

原始日志仅保留 SHA-256 与结论：

- 最终 136 例通过，`7d3b10a1e8836f9a2041295f1ac47de095b1bd9388305d04d8d6f50edbcf3a0a`。
- 前一版主仓 `be8bf52bdc7e42b3c70236ffae7e2712c63886a8` 的初轮索引已含同目录的下一批候选修改，脚本在干净检查处停止，`b2a38eebd1ce84c8633cb32aa50015c8bb37b24f702c148366c1dd8a936b223f`。换用独立干净检出后，宿主测试模型缺少 Copy、裸指针不支持 Default，E0507/E0277，`35379da676426aaf3aed93a8b093361f76813c6a263d46a570d7196165d3fa56`。修正临时测试类型，初版 120 例通过、有一项重复的接口可见性警告，`11b49ee7e6de4203b88be439d7e9b14f4475db55297f576eaaeecc883509c38a`。最终版收窄该测试字段可见性、启用拒绝编译警告并增加上述两组计费对照。未为测试修改任何产品代码。

根代理在同一提交的独立干净检出复跑 136 例，完整输出 SHA-256 与最终版完全一致；另复跑旧 120 例版本，输出 SHA-256 `77c0c8ec029d6d4d25330c88c6e189248dc60ebd1b57160015b64e184d8aef92`。生产入口未接入真实保管方和凭据提供方，固定 logind 缺同代可信交接；未进行双固件验收，不勾路线图。
