# 协作调度工作线程成对准入与回滚

2026-12-25 UTC。对应主仓 `21970637257cf96772d92217b8100ca12a9bb355`。独立验证基线 `1e726a0d2b9a16a7e52144fcf753712ca831715f` 的同内容树 `44aa43eb95ebabc0d9e66f7b85c9eabf78cc8858`，本地 `c4260c441fe5c513cf389ab7465c255871dd8f8c`。单独应用补丁为 `c2188443471d30e0e7127b3751e9860b4828a406`，tree `01e069edac4393cb82d774a98b66844d6308a9dc`。若合并其他变动，正式整合结果另记。

原内核 `sched` 调用的 `os_scheduler_demo` 依次独立创建 A、B；任一申请失败，另一项仍可运行并产生单边轨迹。演示总体返回失败，不是原有成功结果误报。修复在现有单核锁定区完成两项准入，失败时尚未派发；部分申请与正常 join 共用脱链、栈、描述符、空组释放路径，回滚不消耗线程编号、不增加 join 计数。持抢占保护的调用者不再先创建无法 join 的工作线程。公共接口、单线程构造、其他线程的 join 规则及优先级策略不变。针对现有调度演示，未新增用户态进程创建接口。

## 命令与关键结果

Linux x86-64 容器，Rust 1.85.1、GCC 14.2.0、Clang/LLVM 19.1.7；单任务，UTC、C 区域。宿主成对准入用实际 scheduler.c、sched_policy.rs、sync.rs、slab.rs、kvmem.rs。C 侧 GCC 开 UBSan，另跑普通 Clang，Rust 无插桩。时钟、IRQ 标志、物理帧后备和 ucontext 由台架提供，使用标准资源失败回调，不运行机器中断、硬件切换、页表或用户程序。

```sh
# H 指独立宿主夹具目录，输出子目录尚未存在。
CC=gcc nice -n19 bash "$H/run.sh" "$D/baseline" before # 父树
CC=gcc nice -n19 bash "$H/run.sh" "$D/gcc" fixed # 候选
CC=clang nice -n19 bash "$H/run.sh" "$D/clang" fixed
# 两树各编译两个预算配置 b=0/1
nice -n19 make -j1 --no-print-directory -B VERSION=dev SCHED_TTY_BUDGET="$b" build/obj/src/kernel/scheduler.c.obj
llvm-size build/obj/src/kernel/scheduler.c.obj
```

- 原树 2 个描述符申请位置和 8 个栈页映射位置逐一失败，10 例可重现 `trace=AAA` 或 `trace=BBB`、`reclaimed=1`。这是原行为对照，非候选测试通过。
- 候选在两种编译器、预算开关两档每组分别得到相同结果（不累计）。覆盖受保护调用、A/B 各资源失败、29/30、61/62、93/94 既有工作线程时的分组边界、125/126 槽及 508/512 已分配栈页。逐次对照失败前后的派发数、join 计数、就绪集合计数和帧/栈映射分布；失败不能让已有任务运行。紧接着创建单线程并校验连续 ID 和一次性 join，正常双线程仍交替执行 `ABABAB`，含显式退出和入口返回。最终只有 idle 的四个栈页。
- 既有独立 `lifecycle.c`、`edges.c`、`chains.c` 台架，以 `gcc -std=c17 -O2 -g -Wall -Wextra -Werror -DOS_WORKER_EVENTS=1 -Iinclude -Isrc/kernel -fsanitize=undefined -fno-sanitize-recover=all -no-pie` 分别链接实际 scheduler.c、sched_policy.rs、sync.rs 和宿主单调计时入口。覆盖 1024 轮超时与晚唤醒、128 轮可抢占工作线程等待、32 × 126 槽回收、512 轮同步与退出通知、126 层循环和 375 次过期反向等待。三组检查依次 178233、189445、1581924，均归还全部工作线程。
- COFF：初稿两档 .text 8536/8792 B，仅共用构造检查的中间稿 8392/8648 B。在创建冷路径标记后最终为 8200/8456 B，比基线 8274/8530 B 各少 74 B。BSS 780/796 B，保持不变。未从目标对象推断完整 Live 镜像大小。

```text
partial alloc=1 map=0 trace=BBB reclaimed=1
partial alloc=2 map=0 trace=AAA reclaimed=1
BASELINE_PARTIAL=10
PAIR_PASS rejected=1478 fresh_checks=1478 successful_pairs=130 switches=9015 next=6300 live_frames=0 live_stack_pages=4
PAIR_HOST_PASS
JOIN_REGRESSION_PASS
```

本次仅宿主，不使用客机、真机、磁盘或加速，没有运行截图。未验收普通用户进程、调度公平性或跨进程通信；不改变路线图勾选。

## SHA-256

完整日志仅保留摘要。

```text
b4baae8e532f1977eb423c456e593bde9332b569a9ba4ccbf018cb6b3c24c2c5  logs/cold-pair-0.log
e1bbfde2b58bccbcfc0ff0ec399c6bc2ff57903191a931837cc5fb0cee3be879  logs/cold-pair-1.log
cc2e9717b226ef7b036614823e1f38616ff36dc94131acd6d61e0971e11df339  logs/confirm-clang.log
ef674b61db0a0c3bbb41ca73696d03be18775085441c5f0603646efdf021bb53  logs/confirm-gcc.log
9ace62639443f7eb37858cc9a071d80df4999d454eea46cd8985c030d4e19ae1  logs/initial-base-0.log
422f1c7f77f66366ac1911627e875a50904103094b0de7dd22b0185c30d59d2a  logs/initial-base-1.log
91bda6ada23f35a4595b97b748e95792888f984b13f902dd43770eef6d4283e1  logs/initial-pair-0.log
acc31141908a37975b0d75e11a066190ec75a460d13f0eb1c697900167edb866  logs/initial-pair-1.log
6cdd674453dfc603b17bf9e7a231adc3cb294866a5b9ec0826be952ab127962a  logs/joins.log
e08b7d394646fe17d11c6b37c694b96d03f8bde0241287cf4b176da607853f63  logs/noinline-pair-0.log
a2cf409d9c95b5e1a1c1b547cd2e90cc389e8f0915429244bb3102d2f769879e  logs/noinline-pair-1.log
17b80f9d19d51e9a671713ea0ff63a95491f482d0651c317745d79bcb24a636f  logs/probe-base.log
26216630a0267bf3bfced81b26334fcb3f69b0dd86fa786de1193552107273fb  logs/probe-pair.log
7ba42fd253f65eb0d1948018f82bf33986991f759155fda0cfccec466a57e69e  host/hal.c
78cbedebd117426fa9cf6a6c75dc25011df26f95e34e844588470866766d2b09  host/run.sh
2fe6b5688c391e33db77c98d90aa127561aaf987fac890b15df8f912789c7686  worker-pair.patch
```
