# 3A-1 / 3A-2：事件集合撤销定时器时的保护深度边界

2026-12-25 UTC。归档对应主仓 `95e2c7e3a42e37237f3b086d55a433382d046d90`。以下为集成前的配对验证：基线 `3f7d5de644ca7e15ad90720740a2f5f1fbfb6f6d`，本地候选 `062c7a332521c1e0615512217ef4dc2f359c6d7d`，tree `0445ebefee194cc95a10a20539627fdda7aeac86`。如有重基，集成结果另记。

## 结论与范围

- 基线：可信 BSP 线程的抢占保护深度为 `UINT32_MAX-1` 时，事件集合多取一层保护后没有余量供定时器再取一层。原实现忽略了撤销失败，仍丢弃有效标记并报告成功。四集合占满 32 项，16 次单独移除、2 次整组关闭后仍占 32 个待派发槽，新登记因容量耗尽被拒绝；到期后 32 次无效回调才清空。**这是人工合成的保护计数极值，不是常规负载下观测到的泄漏。**
- 候选：底层定时器的非零标记和常驻所有者已知。此处 `INVALID` 对应保护嵌套失败；返回已有的 `OS_EVENT_CONTEXT` 并保留来源，退出外层保护后可以重试。事件集合的 BSP 保护期间嵌套深度固定，若溢出，第一项需撤销的定时器即失败，尚未清除任何来源。已派发回调仍按原标记失效机制处理。
- 未改变 ABI、所有者规则、普通定时顺序或默认配置。无进程或用户态接口，不勾选 S3-TIME、S3-EVENT 或其他路线图项目。未验证整机镜像、硬件中断、真实切换、QEMU、真机或用户态；纯宿主测试无客机画面。

## 环境与复现

Linux x86-64 容器，无虚拟化；Rust 1.85.1、GCC 14.2.0、Clang 19.1.7、GNU binutils 2.44。实际编译 `scheduler.c`、`sched_policy.rs`、`clock.rs`、`timer.rs`、`event_set.rs` 和 x86-64 的宿主时钟计数适配。夹具直接设置保护计数起点，模拟 PIT tick、IRQ 开关、可用页数和协作线程记录，禁止真实切换。GCC 对 C 侧使用 ASan/UBSan，未启用泄漏检查；Clang 独立编译，不声称 Rust 有 sanitizer 插桩。手动编译的三档为裁剪、常规、常规加内存压力通知。

从各自主仓源码根目录运行；E 指此次测试夹具目录（`run.sh`、`guard.c`），输出目录不可已存在。未改变构建工具或固定版本。

```sh
umask 077
export LC_ALL=C TZ=UTC
T=$(mktemp -d)
# 基线用 mode=base；候选用 mode=fixed
for cc in gcc clang; do
  nice -n19 bash "$E/run.sh" "$T/$mode-$cc" "$cc" "$mode"
done
# 候选另以产品 Makefile 核对默认、启用压力通知的 UEFI 对象
nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 build/obj/src/kernel/event_set.rs.obj
nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 MEM_PRESSURE_EVENTS=1 build/obj/src/kernel/event_set.rs.obj
```

## 关键日志与失败

- 初次基线 GCC 在三档均复现。候选第一次 GCC（`fixed-gcc-01`）在裁剪档出现 `mixed: Assertion !os_event_timer_take_v1(OWNER,s,timers[j]) failed`。夹具误以为已过期的某一项改期到“现在”就一定最早；实际上其他较早到期的项先派发。仅修正夹具，先将同组待发项全部移至共同的未来时间，再轮流改期至当前时刻；第二次 GCC 三档均通过。最终另加纯已派发来源、普通来源和工作线程观察检查，两套编译器在基线、候选分别重跑三档，结果一致。
- 每档结果（不跨编译器或档位重复累计）：

```text
base:  remove=16 close=2 reported=OK (lost tokens), pending_after_cleanup=32
base:  obsolete callbacks dispatched=32
fixed: remove=16 close=2 reported=CONTEXT (retry succeeded), pending_after_cleanup=0
fixed: obsolete callbacks dispatched=0
mixed=2048 preceding generic/FIFO=7168 timer removals=4096 delivered=5120
generic and delivered-only cleanup OK at guard boundary
```

常规和压力两档额外验证失败后工作线程观察保留、成功后撤回；压力档验证失败后仍可采样、通知、重装定时器并最终清空。错误身份与无效标记优先级未变。候选两份由 Makefile 生成的对象均与相应独立编译对象逐字节相同。

| UEFI event_set 对象 | GNU size 的 text：基线 → 候选（B） | bss（B，未变） | 外部 os_ 定义数（名称未变） |
|---|---:|---:|---:|
|裁剪|7,332 → 7,062|2,216|12|
|常规|10,224 → 9,946|2,240|29|
|压力|12,408 → 12,150|2,296|31|

对象差异不等同于最终 PE 容量变化。头文件去掉注释后相同，Markdown 链接和代码围栏、路线图勾选未改；`git diff --check`、基线 `git apply --check --index` 通过。

## SHA-256（全量日志仅保留摘要）

```text
dbea4c0b0d0bba9c623a70abb06f3e7b15f65a5230e858480a49efa8817d8ebb  host/guard.c
542a9f4c5de20b4a3295b377d07f0ba15a3441802ce938d4e41533024b87e1b2  host/run.sh
fbc9090bc1a606286eb74754d6d7b796ea0f38f93fab4253dce5fb9d1ba3889d  logs/base-clang-final.log
afd57f8510db15419af074a457f58f9e2014cbcd1c30e6dbf4fcc479c9c23009  logs/base-gcc-final.log
afd57f8510db15419af074a457f58f9e2014cbcd1c30e6dbf4fcc479c9c23009  logs/base-gcc.log
5281cf2e12cc72d90fc4fc54d4f63a7a7f75441d3e215a78ecd20ddd6c89d24a  logs/contract.log
943b757bde3a018f8a2a355c232dc9dedb75c193ab4a7ac44a25772540087711  logs/fixed-clang-final.log
dfb5cb3d404162e9bd07f374fe143b7c84b3a5d2c7e3e225d32d7e0b668c610b  logs/fixed-gcc-01.log
1fdf0209a3b4d616e41fa5855c5624ba55d441d4937c1ed5a347865368d8d23a  logs/fixed-gcc-02.log
de0a7d951ec7abc2d381835def5ec4005ae7259abd52b10a11006cdc54f0a36e  logs/fixed-gcc-final.log
7ae3ea376e68bd8e1e56717cceb7de2282b7857554f70ddd70aaa32eaf145ef2  logs/make-object.log
```

## 已推主仓整合树复验

主仓 `95e2c7e3a42e37237f3b086d55a433382d046d90`，树 `011c3922b9d191d805cf834a3cfa1d668cb8f6a2`，父提交 `e99d3c462c2363502e5d1e5e9884d40bf5a2b65f`。GCC（C 侧 ASan/UBSan）与 Clang 的 minimal / regular / pressure 三档都通过。主仓默认和紧凑（`RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1`）分别 clean `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`；Live PE 1,019,392 / 1,031,168 字节，后者距上限 512 B。极端保护深度与取消原子性由宿主夹具验证；这一提交没有运行客机，不声称该边界在客机实测。

```text
PROFILE=minimal MODE=fixed
PASS
PROFILE=regular MODE=fixed
PASS
PROFILE=pressure MODE=fixed
PASS
PROFILE=minimal MODE=fixed
PASS
PROFILE=regular MODE=fixed
PASS
PROFILE=pressure MODE=fixed
PASS
de0a7d951ec7abc2d381835def5ec4005ae7259abd52b10a11006cdc54f0a36e  gcc.log
943b757bde3a018f8a2a355c232dc9dedb75c193ab4a7ac44a25772540087711  clang.log
e3a61148455fed6fe95a4949858584ba909d250fb47f8aab0dafb83142f598a8  default.log
d2830c560eae67dff4543fe28b0e3dc89711b57ca8efb6a0939cec6d12aff2aa  tight.log
```
