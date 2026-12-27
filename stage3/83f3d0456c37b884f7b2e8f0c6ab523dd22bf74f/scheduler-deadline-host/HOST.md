# 3A-1｜单调时钟、有限休眠与可信队列轮转（宿主专项）

2026-12-27 19:07–19:10 UTC，独立 Linux x86-64 云容器（内核 6.18.64），CPU 宿主进程。无虚拟机、固件、介质、外设、网络服务或图形界面，不涉及加速和截图。主仓 `83f3d0456c37b884f7b2e8f0c6ab523dd22bf74f`，树 `4a220c9e2f78cecc871de88e0ccc2db82d96e764`。测试前后工作树未修改，结束时远端 main 仍为该提交。

**结论：32/32 组合通过。** 这组有限用例没有发现应修改的时钟换算或队列次序问题。默认控制台轮询预算关闭，在本例满载轮转中两个控制台轮次间可经过 252 个工作样本；选用预算后样本数显著减少。不据此修改默认值、判定任何服务超时的成因或勾选路线图。

## 复现

在主仓检出上述提交，用 `QA` 指向同放 `run.sh` 和 `queue-clock.c` 的仓外目录：

```sh
git status --short
git diff --check
(cd "$QA" && sha256sum -c SHA256SUMS)
set -o pipefail
bash "$QA/run.sh" 2>&1 | sha256sum
```

- GCC 14.2.0 -O2 + 不恢复 UBSan（仅 C），对应 Rust 1.85.1 -C opt-level=2；另测 Clang 19.1.7 -Oz + 同版 Rust -C opt-level=z。各自测试 `OS_SCHED_TTY_BUDGET` / `os_sched_tty_budget` 关、开，8 种频比各占一个独立进程。未启用可选工作事件。
- 直接编译主仓 `src/kernel/{clock,timer,sched_policy}.rs`，C 测试包含未改写的 `src/kernel/scheduler.c`；`src/arch/x86_64/clock.c` 以 `OS_SHELL_HOST_TEST=1` 接到合成 `os_ticks()`，没有执行 CMOS、PIT 或其他硬件 I/O。调度器的线程记录与队列由测试布置，架构中断标志、空闲等待和上下文切换均为合成桩，只观察所选槽和超时状态。单休眠者测试在切换桩中分别模拟到期前一拍、截止拍的调度检查。
- 以下计数均按单个编译器和单个轮询配置列出，不把相同输入的不同编译配置当作新增场景。

## 已执行

1. `conversion_tests`：频比为 1193182/11932、1/1、1/4294967295、3/2、1000000000/1、1000000001/1、4294967295/1、4294967295/4294967295（源 Hz / 每拍周期数）。每比率 8,417 对计数和延迟，用独立 128 位整数核对整段向下取整、饱和、相对截止及首个不早于截止的 tick。合计 269,344 次转换，176,655 次接受、92,689 次预期拒绝；拒绝时输出不变。另核未初始化、无效频比、重复设置。没有给真实设备编程。
2. 以下用例仅用当前 PIT 比率。 `sleep_test`：控制台和普通计算槽各 256 次相邻截止，共 512 次；另检查相等、已过、无效、跨多拍、最大有效纳秒及普通 tick 休眠饱和。 `ties`：截止前正常唤醒 16 次、取消 16 次；恰到与晚到合计 64 次均归超时。 `cohort`：相邻两拍分别轮转 63、125 个就绪工作槽，另一个无限 park 不自行到期。
3. `callbacks`：满 32 槽、溢出拒绝、原令牌提前或推迟、同期限取最早登记、无效改期保留原项、过期撤回、回调内再次登记与禁止休眠、反向和正向调整墙钟；32 次回调按预期次序逐轮出队。
4. `masks`：512 个就绪图模式 × 128 个游标与独立线性轮转比较。 `critical`：双层保护内 6 次合成工作采样，只在最外层释放后换槽。 `interleave`：126 个工作槽交替主动让出和零拍休眠；开预算时控制台在第 8 个样本后插入并休眠两拍，下一位为槽 10，余下次序不变。
5. `rotation`：126 个持续就绪工作槽，权重 1/2/3 周期重复，16 圈无跳号。每行 2,016 次工作槽访问、4,032 个工作样本，系统槽不注入采样。每轮空闲时控制台休眠一拍，有工作时让出。摘录：

```text
budget=0 busy=0 visits=2016 samples=4032 polls=16 maxspan=252
budget=0 busy=1 visits=2016 samples=4032 polls=16 maxspan=252
budget=1 busy=0 visits=2016 samples=4032 polls=336 maxspan=12
budget=1 busy=1 visits=2016 samples=4032 polls=448 maxspan=9
ties: wake=16 cancel=16 timeout=64; ring: masks=512 cursors=128 voluntary=126
PIT-ratio: consecutive sleeps=512 callbacks=32 cohort=63/125 critical=ok
```

## 静态判断及边界

- HAL 源码按名义 1,193,182 Hz、目标 100 Hz 取整数分频 11,932，周期约 10,000,150.857 ns。报告的分辨率向上取整为 10,000,151 ns，不等于任何起点都恰好等一拍。换算和回调的排序基准是单调时间，不是墙钟。
- 控制台策略使用工作样本，忙轮阈值 8、空轮 10，仅在符合条件的让出或完整轮次后插入，仍受权重、协作任务与保护区影响。上述最大间隔是这个合成工作集的观察值，不是实时上界、真实秒数或启动服务证据。
- 未运行完整镜像构建、任何 QEMU/真机、硬件中断、真实栈切换、终端输入、真实用户态、挂载服务或长时压力；不构成双固件冒烟、接口全覆盖或阶段关闭验收。本次主仓无补丁。

## 记录摘要

- 预编译 Rust 三个宿主目标并核对未解析符号符合已有时钟/定时器接口，成功。首轮（不含 `ties`、`masks`、`interleave`，C 源 SHA-256 `58936c86c76681e6ed55069f087237c558d64e894e91f0874e8d2284e842eb1a`）32/32 成功，全量命令输出 SHA-256 `841f70227a65ed4e6f353d69b4f177af6d527022f1847fef4b58071bd84103ae`。
- 补全三组断言后再跑 32/32 成功，全量命令输出 SHA-256 `cab6c4fbde6b8bebaa71a1df136d847d58c1ff05026e544b69479e6977c09f85`。私有轻量复跑清单 `SHA256SUMS` 的 SHA-256 为 `464fca681ec125f42d2edf8e74ff6eba5ea1ec742056874e637d4035ec9af51f`；未保存全量日志、目标文件或可执行文件。
#!/usr/bin/env bash
# Run in the main checkout; keep this directory outside its source tree.
set -euo pipefail
export LC_ALL=C
here=$(cd -- "$(dirname -- "$0")" && pwd)
d=$(mktemp -d)
printf 'main=%s tree=%s\n' "$(git rev-parse HEAD)" "$(git rev-parse 'HEAD^{tree}')"
rustc --version; gcc --version | sed -n 1p; clang --version | sed -n 1p
for cc in gcc clang; do
    if [[ $cc == gcc ]]; then
        cflags=(-O2 -fsanitize=undefined -fno-sanitize-recover=all); opt=2
    else
        cflags=(-Oz); opt=z
    fi
    for budget in 0 1; do
        echo "cc=$cc rust-opt=$opt budget=$budget"
        for name in clock sched_policy timer; do
            cfg=()
            if [[ $name == sched_policy && $budget == 1 ]]; then cfg=(--cfg os_sched_tty_budget); fi
            rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort \
              -C opt-level="$opt" -C no-vectorize-loops -C no-vectorize-slp "${cfg[@]}" \
              -o "$d/$name.o" "src/kernel/$name.rs"
        done
        "$cc" -std=c17 -Wall -Wextra -Werror "${cflags[@]}" -ffunction-sections -fdata-sections \
          -Iinclude -Isrc/kernel -DOS_SHELL_HOST_TEST=1 -DOS_SCHED_TTY_BUDGET="$budget" \
          "$here/queue-clock.c" src/arch/x86_64/clock.c "$d/clock.o" "$d/sched_policy.o" \
          "$d/timer.o" -Wl,--gc-sections -o "$d/probe"
        for rate in 1193182:11932 1:1 1:4294967295 3:2 1000000000:1 1000000001:1 \
                    4294967295:1 4294967295:4294967295; do
            "$d/probe" "${rate%:*}" "${rate#*:}"
        done
    done
done
 
主代理在另一个干净检出独立复跑，32/32 通过，全量日志 SHA-256 与上述最终值一致。未运行来宾，主仓未改。
