# 工作线程的私有准备、集中发布与脱表回收

2026-12-25 UTC，主仓 `72a38efa28a7bd8f46fefb770c903c5823c37aa3`。宿主专项基线 `f6513a1529fc3ac15134c33df1d1d7bafbeaf681`，单独应用候选后的树 `ac9e9eb49f2025e2a6ce1ad6189d2d4f2ff14434`，`src/kernel/scheduler.c` blob `3141684f34035d2a8ffe321acdf0c6106e1a41bc`。若并入其他改动，以整合验证另记。只调整已有单核调度器内部生命周期，不改变公共接口、工作线程授权或成对调度演示的准入规则。

基线在 HAL 构造初始上下文前已推进线程编号；归还栈时，栈预算尚未扣除，最后一个线程所属的空动态组仍挂在索引中。这是关中断期间的**内部先后顺序**，未观察到外部调用者看到半成品，不据此声称旧版本泄漏。候选先准备记录、栈和初始上下文；唯一的无分配发布步骤同时处理编号、槽位、组索引和预算。失败不发布；正常退出仍保留资源至其他线程成功 join。回收先脱表、扣账，再与失败路径共用逆序释放；永久控制台和 idle 记录不交给该释放路径。

## 范围与命令

Linux x86-64 云容器，Rust 1.85.1、GCC 14.2.0、Clang/LLVM 19.1.7，UTC、LC_ALL=C。GCC 宿主 C 开 UBSan，不把普通 Clang 或 Rust 对象算作已插桩。专项通过既有可信内核构造、退出和等待接口驱动实际 scheduler.c、sched_policy.rs、sync.rs、slab.rs、kvmem.rs。台架在同一翻译单元只读核对内部状态，替换时钟、IRQ 标志、帧后备与上下文切换，逐次模拟分配或映射失败；不修改产品入口。另以独立目标文件链接既有回归。未操作真实硬件、活动用户地址空间或外部磁盘。

```sh
# 从相应源码根目录运行；H 为专项夹具目录，D 为新输出目录的父目录。
for cc in gcc clang; do
  CC="$cc" nice -n19 bash "$H/run.sh" "$D/probe-base-$cc" base   # 基线
  CC="$cc" nice -n19 bash "$H/run.sh" "$D/probe-src-$cc" fixed  # 候选
  CC="$cc" nice -n19 bash "$PAIR/run.sh" "$D/pair-$cc" fixed    # 既有成对回归
done
# 既有查询控制器台架；各自遍历 SERVICE_RETRY_POLICY=0/1。
for scope in boundaries fixtures; do
  nice -n19 bash "$CLOCK/$scope/run.sh" "$D/clock-$scope" 1
done
# 生命周期、同时等待和同步回归，使用单调计数台架 os_clock_counter_v1() 返回 os_ticks()。
for unit in sched_policy sync; do
  rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=2 \
    -C no-vectorize-loops -C no-vectorize-slp "src/kernel/$unit.rs" -o "$D/$unit.o"
done
for name in lifecycle edges chains; do
  gcc -std=c17 -O2 -g -Wall -Wextra -Werror -Iinclude -Isrc/kernel -DOS_WORKER_EVENTS=1 \
    -fno-omit-frame-pointer -fsanitize=undefined -fno-sanitize-recover=all -no-pie \
    "$S/$name.c" src/kernel/scheduler.c "$D"/{sched_policy.o,sync.o,tick.c} -o "$D/$name"
  timeout 35s nice -n19 "$D/$name"
done
# 两树分别跑默认、RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1、
# IPC_CLOCK_QUERY=1 SERVICE_RETRY_POLICY=1 三组 flags。
obj=build/obj/src/kernel/scheduler.c.obj
make -s -B "$obj" "${flags[@]}"
llvm-size -A "$obj"; llvm-nm --defined-only --extern-only "$obj"; llvm-nm -u "$obj"
llvm-objdump --no-show-raw-insn -d "$obj"
```

## 结果

- GCC、Clang，调度预算开关两档，各组结果一致，计数不叠加。现有工作线程数 0、1、29–31、61–63、93–95、124–126；4–16 页与计算线程权重 1–3。每组 1,138 次准入和一次性回收（含显式退出 569 次、计算线程 39 次）；2,060 次拒绝含 20 次槽/页预算不足、组和记录分配失败、栈逐页映射失败。失败前后派发、可见负载、栈页映射、堆帧、ID 游标、预算与 join 总数不变。清理未发布记录 1,788 个、未发布组 474 个，这两类可重叠。结束只剩 idle 四页，无工作线程堆帧。
- 基线对照与候选均符合各自预期。计数分别指：初始上下文建立时 ID 已提前推进；释放栈时预算未扣；最后一个组内工作线程释放栈时空动态组未摘除。
- 已有成对回归每档 1,478 次拒绝并重新接纳、130 对正常运行。等待与同步三组共 178,233 / 189,445 / 1,581,924 次检查，含超时重试、可抢占工作线程、互斥量交接、126 层循环与过期反向等待。
- IPC 时钟每档 1,021 次边界事务，34,203 次零期限探测；正常、取消、资源耗尽和两处绑定拒绝回归通过。启动未激活的工作线程仍先退出再回收，不把已绑定身份视为可撤回的私有 ID。
- 三组 COFF 的 .text 分别从 8,200 / 8,456 / 8,328 降至 8,014 / 8,270 / 8,142 B，.rdata 合计 764 → 708 B，BSS 不变。反汇编 publish 均无调用；导出的 os_* 和内核依赖不变，少一个编译器生成的 memcpy 引用。不从目标文件推断 Live 镜像尺寸。
- **校验脚本两次返回非零**：初稿三档编译成功，比较所有 COFF 外部符号时，发现三条已合并的诊断字符串也被列作只读 COMDAT 符号；终稿恢复单独的组回收诊断并共用一次发布代码。第二次对象编译成功，但要求导入逐字相同的比较发现少一个 memcpy 引用。逐项核对后，终检要求 os_* 导出一致且导入只允许移除 memcpy，三档全部通过。非产品运行失败，原始失败日志同列摘要。

```text
PASS mode=base early_ids=1138 late_pages=1138 late_groups=69 group_joins=69
PASS mode=fixed early_ids=0 late_pages=0 late_groups=0 group_joins=69
PASS prepared=1138 joined=1138 explicit_exit=569 cpu=39 rejected=2060 caps=20 private_records=1788 private_groups=474 idle_pages=4
PAIR_PASS rejected=1478 fresh_checks=1478 successful_pairs=130 switches=9015 next=6300 live_frames=0 live_stack_pages=4
PASS transactions=1021 phases=11 take_checks=67590 context_switches=3674 unbounded=0 zero_deadline=34203 live=33182 parked=612 tick0=32 reclaimed=1021
PASS repeated=2048 modes=sample,cancel-pre,cancel-parked,timeout-at-30,cancel-queued joins=2054 all-slots-reused=2060 switches=7388
JOIN_REGRESSION_PASS
COFF_ABI_PASS
```

仅宿主与目标对象构建，无客机截图；双固件、介质和完整构建须看整合验证。未实现或验收普通用户主线程绑定、进程退出结果、用户通信、孤儿接管或系统调用，不改变路线图勾选。

## SHA-256

全量日志只保留摘要；另列专项台架和候选差异摘要。

```text
6083c0dec37bb9d9f493080c657f42a8a9ba6a07f79b8bdddd47d69ffa8adbd4  logs/clock-boundaries.log
dd3cd4df1a59c7e40a4af8452b5d51b3d4fe5fd487ea93a8c7c76d6879478923  logs/clock-fixtures.log
e3249a455b13445f8a5ee5b7f21a055e54f891131e4ba5dbcd0a93a532fb0bce  logs/coff.1.log
53710a153905421b406d6f6c0b60636978e5802821aa2ce4c7dc2ba5361cc168  logs/coff.2.log
13e502fb90d932d0c77ecfc9cc82adfc5653e563c4e32339a7f4638ce716bebf  logs/coff.3.log
538eda30e64e646e67942b90e433d143e8a190ea104f378d1575d97033d5c185  logs/joins.log
3f891ed792ceef9ff3a4c3d1de0aa257ba00ef37462a0183ceec3e96cf4f48a7  logs/pair-clang.log
da39d64320818e9c00758e480c1115cfc8a7b096fa747e82b6fb8495ba01211b  logs/pair-gcc.log
53f4afce73f4e35b76bf6a865a14d41945cd4c04260940b9a575d8d38da88249  logs/probe-base-clang.log
2636f64771158f3de5bceae198d7781c87d141960be72094a4bbeb70d5bd9c0e  logs/probe-base-gcc.log
a73135ebd7f484bf4bfd02d5a283a686c2a30ed9a7b1c60d8fb3c4e6f8f16a1a  logs/probe-src-clang.log
0c31da79914e0eb669bfd7610d20849e1f43a3e67e176e5568dbf72271661eb7  logs/probe-src-gcc.log
489ae6c4778bab70652ca73003aeb5eb7c60cd0ecc597e361ffd60d8434c2a7c  host/run.sh
a09f7d43eceba88e022722f369e6252c19dbcdcde05bed7539466baaaac7bae7  host/ownership.c
773559dbb03a33cc7eb764917c1be567903597661eabd3f31b75b50a95aa694d  private-worker.patch
```
