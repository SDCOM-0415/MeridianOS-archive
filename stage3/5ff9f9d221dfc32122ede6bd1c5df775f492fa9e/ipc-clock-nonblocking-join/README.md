# 时钟查询按调度器状态非阻塞回收协作工作线程

2026-12-25 05:30–05:31 UTC。对应主仓 `5ff9f9d221dfc32122ede6bd1c5df775f492fa9e`。独立测试基线为主仓 `26d16a281813e22a263f2c08d2a986ca9078c074` 同树 `bb46005e4113073a6fddc000362a73099b0ada5e`，独立候选树 `ff911d61efe18a54d5a4adb1c5046242a02306fb`。若主仓另有并行改动，最终整合树另记。

仅 `IPC_CLOCK_QUERY=1`。控制台不再根据工作线程私有的 done 标志调用无限期 join。它改用 `os_thread_join_until_v1(worker,0)`：调度器已确认退出才回收；仍活跃则本次未收取，不登记等待、不阻塞，也不改变 30 tick 的业务截止时间。仍由 FIFO、完成记录和请求代次共同验证回复。未改变授权、IPC 绑定、重试、系统调用或默认构建开关。

## 验证条件与命令

x86-64 Linux 容器、glibc 2.41、GCC 14.2.0、Rust 1.85.1、Clang 19，单作业、UTC、C 区域。外部宿主夹具链接系统源码中的调度器与策略、IPC、EventSet、同步、时钟、定时器和查询控制器。仅替换 HAL、栈分配、计时与诊断；实际 C 调度器在 glibc ucontext 上切栈，不是 x86-64 硬件中断。C 使用 `-std=c17 -O2 -Werror -fsanitize=undefined -fno-sanitize-recover=all`；Rust 使用 `--edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort`，IPC 优化等级分别为 2 和 s，未为 Rust 开启 sanitizer。原夹具保留准入拒绝用例：只能将一次存活核验降低为失败。新增夹具仅统计真实调用和检查调度结果，不注入返回值。以下的 F 为测试夹具本地目录；B、OUT 均为空白输出路径。每档重试策略 0/1 分开验证，数字不累加。

```sh
# 基线与候选分别在源码根目录
nice -n19 bash "$F/fixtures/run.sh" "$OUT/route" 1
# NEW：基线 0，候选 1
nice -n19 bash "$F/boundaries/run.sh" "$OUT/bounds" "$NEW"
# 每组重试开关单独构建目标对象
nice -n19 make -j1 --no-print-directory VERSION=dev BUILD="$B" IPC_CLOCK_QUERY=1 SERVICE_RETRY_POLICY="$retry" "$B/obj/src/kernel/ipc_clock.c.obj"
llvm-nm -u "$B/obj/src/kernel/ipc_clock.c.obj"
llvm-size "$B/obj/src/kernel/ipc_clock.c.obj"
```

## 结果

- 原先 2,048 笔重复事务、两 VT 的准入与实际容量不足回滚均通过。每档合计 2,054 次回收、2,060 轮全槽复用、7,388 次切栈，前后相同。
- 边界对照每档 1,021 笔、11 类进度、67,590 次状态拉取、3,674 次显式调度切栈。覆盖启动时 tick 0、就绪、挂起、唤醒、回复已提交、29/30 tick 边界、取消、饱和计时、非发起 VT、重复轮询及回收。调度器确认所有 1,021 个工作线程均恰回收一次；旧调用在协作模型下也未实际挂起。新路径零截止未收取 33,182 次，共 612 次命中挂起线程、32 次发生于 tick 0。回收尝试没有一次触发切栈。
- 两档目标 COFF 对照通过。仅看 text：重试关 3,003 → 2,979 B、重试开 3,541 → 3,517 B；新对象引用 `os_thread_join_until_v1`，不再引用 `os_thread_join`。这不是 PE 体积或启动结果。
- `git diff --check`、文档原有链接、围栏、勾选未变。该验证没有双固件启动、整机镜像、真机或截图，未测试用户进程、跨进程 IPC、父子等待或新增 ABI。

```text
PASS repeated=2048 modes=sample,cancel-pre,cancel-parked,timeout-at-30,cancel-queued joins=2054 all-slots-reused=2060 switches=7388
PASS transactions=1021 phases=11 take_checks=67590 context_switches=3674 unbounded=0 zero_deadline=34203 live=33182 parked=612 tick0=32 reclaimed=1021
TARGET_COFF_PASS
```

## SHA-256（日志仅留摘要）

```text
cc6834361e53ecafc78d2375f6567776ec6a355b4bc9c9a6b719de0e3e2d84ce  original/run.log
cc7bdbbb12aa5a0916c12083c4872abe339002d309867900229baae177ec9082  changed/run.log
2cd91a71881d08c33cd6e9695b20c7788ee92b465563b3d116a26c2ba29944e3  old-boundary/run.log
d1704866c9689b7053a04807661c0481a89ccb4f2ed2c4f33500b0365379162d  new-boundary/run.log
9763131925d8d74b376f87fee3177c94451b4746f73b82d0f9bd0446e0c8e369  coff.log
f31ecd9fa4ff3d7a0990e422f83aab97f9cc7c7681439d436890a6caa4e79b27  checked-docs.log
3f6360805d6da802854240f556cbdccb735085730d9c977c6b466be4932668d1  ipc-clock-join.patch
24ebbc86565923078bb0fd25ff98c4c6e9b63075d922537145dee99fae8a09ab  fixtures/clock-route.c
a9fe68796222c6be3e357ee79f8536c9e1d0af32c92f98687aa8f5c36fb13b72  fixtures/hal.c
8fab846fc2e75e778f3cd4c9540db5f67c6e618771aa3d1882bd4bf2c0be74ca  fixtures/run.sh
e58f0fd4367ec973e38df7707b63445212f89c5675288d91509a83652b4038f0  boundaries/hal.c
b2f46d3910b0f9be6e24cd7e7fe53083468bc658caad488fe32cb30a0b91902f  boundaries/joins.c
2033f241cc717ce7083fa493f44d57aa3d1fdbef02e83d51c203b31ce2591e20  boundaries/run.sh
```
