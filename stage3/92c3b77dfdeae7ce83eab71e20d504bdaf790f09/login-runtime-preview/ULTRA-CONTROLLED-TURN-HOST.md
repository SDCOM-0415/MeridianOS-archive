# 安装预览：固定挂载观察前的设备轮询先行（仅宿主）

2026-12-27，隔离 Linux x86-64 容器，Rust 1.85.1，Clang/LLVM 19.1.7、GCC。关联正式基线 ea20b2188cb8bc793cb8447d9075864759831905；下列为独立私有候选，不是该提交的功能。未用虚拟化，未看账户、输入或真实介质，无来宾截图。**仅修正特定队列交错的次序，不表示实际读盘或启动延迟已修复，不验收路线图。**

## 独立树与边界

- 547f641408ecae16279c897c83054b87df07edac → 9356b25bc74f8ab05c359eba926827ddd78d5dac，补丁 SHA256 08b55f6dfd8f043435d8a968928dc6f8f14b0e8e6774903ab3d27ba87c256e7e。git apply --cached --check、git diff --cached --check 与 git write-tree 复核。仅改 docs/installed-init.md、src/kernel/installed_children.rs、src/kernel/installed_child_io.rs。未含排队归因增量。
- 登录创建票据已固定一笔挂载服务 184 B 读取时，若 FIFO 实际先交付设备的较早停止轮询，只有它返回无数据 AGAIN，且重新核对票据、父停泊、两项就绪和真实服务身份、设备请求及应答、挂载映射与原队列停泊、现有两项时限后，才在本轮返回监督者。没有增加同轮轮询、显式线程让出、修改截止、复用样本或调整授权。只为这处判定多读一次已有 os_ticks。创建中 init 自身正停泊、登录服务尚未发布，只可能有一个更早的设备槽；一经答复，任何重试都排在原读取后。下一轮按普通路径重新核对，不携带额外授权或账本借用，原有读取收尾上限不变。
- 未覆盖创建票据先于这笔读取、无较早控制请求、实际收到了停止、请求自身或读盘已耗尽原期限。该候选不能解决首次 BIND/READ 或 READY SEND 的独立耗时问题。即使看到了借用耗时，单凭分桶也不能证明遇到上述顺序，更不能证明来宾已修复。

## 程序与结果

基础命令为 rustc --edition=2021 --cfg os_installed_init --cfg os_native_context --cfg os_native_gate --cfg os_service_tasks，入口 src/kernel/process.rs，角色使用固定合成构建标识。宿主隔离副本加测试入口，使用 --test -D warnings -C codegen-units=1 -C opt-level=2 -C overflow-checks=yes -C strip=symbols；分别启用 --cfg os_installed_ready_trace --cfg os_installed_io_trace 及全关。TRACE_MODE=N 逐例使用独立进程 --test-threads=1 --nocapture。执行实际 dispatch、exchange、spawn、父和依赖检查、poll、pending、finish，停泊、时间、设备、授权回调、映射和输出来自宿主夹具，借用回调只计数和返回失败，不交付映像。

- Rust FIFO 0..27 原树与候选双档各 28/28。正常新旧对照仅 case=1 变动。其真实派发的设备轮询先入队，挂载读取次之，父任务提交登录创建。原顺序 2451（2 设备、4 借用、5 唤醒父、1 挂载），候选 21453（3 空闲刷新），两版一次控制台轮询服务至多一个请求。每次看到挂载读取才会尝试一次该观察，绝不复用设备请求。
- Rust + Clang：clang -std=c17 -Oz -Wall -Wextra -Werror -ffunction-sections -fdata-sections -DMRD_STORAGE_ELF=1，以包含生产 service.c 的测试入口及 mountd.c、sdk/src/bytes.c、start_data.c 链接，使用生产 C observe 调用 Rust 派发和模拟设备。此组手工置入较早的合法设备轮询和创建票据；由上一组覆盖实际提交。0..11 原树及候选双档各 12/12。case=1 从 198 拍开始，截止 200，模拟设备轮询和借用各需一拍；原版尚未进入挂载采样便到截止，IO=7，候选先完成读取、STOP 零期限轮询和最后取时，在 199 拍核对成功，下一轮再借用。只有该项发生变化，停止、取消、到限、采样后到限、投影不符、观测时间及取时异常按原要求返回。
- Rust 交错边界 0..27 候选双档各 28/28。包括零期限及有限设备请求、实际 STOP、取消、拒绝、IO、VFS 返回失败、原截止已到、设备轮询期限已到、父/设备/挂载撤销、进入下一轮后再撤销、挂载不再停泊、两种代次及角色信息变化、控制回复有误、挂载首次复查和末次复查分别到限、更新的设备流水仍在挂载之后，以及冻结时钟下原四次收尾上限。控制台外层轮次与实际存储轮询次数相等。对照摘要：

      C 原树 case=1 final_ticks=0 loans_at_return=1 rc=7 loans_after_poll=1
      C 候选 case=1 final_ticks=199 loans_at_return=0 rc=4294967295 loans_after_poll=1
      Rust case=0 yield=true order=21453 steps=3 samples=1 loans=1 rc=10
      Rust case=9 yield=true order=251 steps=2 samples=0 loans=0 rc=10
      Rust case=12 yield=true order=2145 steps=2 samples=0 loans=1 rc=10
      Rust case=18 yield=true order=21333453 steps=6 samples=1 loans=1 rc=10

  这里 yield 表示结束本轮，非调用 os_thread_yield；Rust 的 rc 为设备轮询结果，挂载返回另有断言。C 的 final_ticks=0 代表没有进行最后取时，4294967295 是 observe 的 CONTINUE，不是服务已经启动。
- 目标对象用基础参数附 --cfg os_installed_authority --cfg os_native_handles --cfg os_native_streams --cfg os_native_sessions --cfg os_installed_login_files --cfg os_installed_login --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=s -C no-vectorize-loops -C no-vectorize-slp --target x86_64-unknown-uefi -C no-redzone=yes。诊断双开 / 仅 READY / 双关 llvm-size 的进程 text 分别 78100→79265、76286→77451、73520→74734 B，data、BSS 不变。llvm-nm --undefined-only --demangle 三档均无新增依赖。llvm-objdump -r 的 os_ticks 引用从 9 至 10。未做整机 PE 链接或固件启动。

## 另查：首轮读盘与时钟

此分项只解释既有样本桶，不改变驱动。审阅 src/kernel/scheduler.c、sched_policy.rs、installed_storage.rs、installed_storage_broker.rs、src/arch/x86_64/interrupts.c 与 virtio_blk.c：控制台为优先级零协作式任务，PIT 仍推进，tick 本身不会让另一服务取得控制台；独占观察中没有主动让出，Virtio 一次一个在途请求，设置 NO_INTERRUPT 并轮询完成索引。不能据此声称没有任何外部中断或确知物理设备时延。

用 rustc --edition=2021 --crate-type=lib --emit=obj -C panic=abort -C opt-level=2 src/kernel/sched_policy.rs 与 clang -Oz、gcc -O2 -fsanitize=undefined -fno-sanitize-recover=all（均 -std=c17 -Wall -Wextra -Werror）编译的 C 夹具联测。夹具引用驱动计数函数正文，构造成功完成事件，不发实际请求。两档均得到：

    synthetic partitions=9375 gaps=26..74 nonzero-waits-min=2 console-ticks=10000 dispatches=0 normal-second-tick=CHECK_MUTEX

对 sample/io/spin/peak 为 6/6/4/3 的观测，I/O 跨度 75–99 拍，轮询合计 25–49 拍，最大单笔可见等待 10–24 拍，三项共 9375 种整数取值组合均可由合成序列表示。至少两笔读取有可见等待；跨度中另有 26–74 拍位于相邻读取的最后一次未完成计时与下次通知后取时之间，可能包括当前完成尾段、反映射/复制、软件复核、下一笔的准备及通知。整段 sample 在此跨度外至多 24 拍。无法分辨其中的 IRQ、宿主调度、介质、PIO 或验证各占多少。另用真实调度策略函数输入 10000 次控制台时钟事件、穿插保护取得释放，未请求调度；普通优先级 2 的对照第二拍进入 CHECK_MUTEX。不是来宾 IRQ 验证。

## 完整日志 SHA256

    ce436d32e698a92914d66cc96c3666e51dcdbd104b04c352e64e1a7939bbd83f  compile.log
    b0c811406abfbf0409a9af3c52a8aeb73297814f5087a6033187deea96a8e0bf  cross-base.log
    2dd4593482b10c803f94c0859e4f59e7c070162529f913fcf6c19964f84df151  cross-next.log
    70e6795b9d5368304a8ac785a60345147d9db4b43714470bbe033dd335b8f896  cross-next_off.log
    a8b1d7cf5cff265e76229c53dc724fddb9f881a605009464dd88e47bd864a90e  fifo-base.log
    9d81c19c37d0dc5085a7e912225188bca54a48631034f2b388adc4e7b6723292  fifo-next.log
    014320c088c8471320dc23c0aaedfb6fda9de9b098ea1d0637f918b031347a46  fifo-next_off.log
    71d104254d3df91e6fc646a9e2537ef434c90fe25b7dec3d822ef5492de681e2  edge-on.log
    71d104254d3df91e6fc646a9e2537ef434c90fe25b7dec3d822ef5492de681e2  edge-off.log
    0772036561b086abd0ba9afc524ed795287e2c8d2d6df8ab49a80c6e4f33793d  elapsed.log
