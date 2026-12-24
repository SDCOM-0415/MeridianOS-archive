# 3A-2：可信 IPC 双端点下线

2026-12-24 UTC。主仓 `856f2d977e885a9a4efc206dc24a61f3aaa383bd`，受验本地 `5f162ba46fa7140c9f81cdecc988539303097b9d`，同树 `4af660dfa82b1ca401109056449fe0e1dda93a16`。归档仅保留关键日志及原始文件的 [SHA-256 和结果](checks.tsv)。没有改产品源码、API 或默认配置。

## 结论与范围

宿主与双固件均通过。未发现本组正常关闭路径需要修改产品实现。

两个 FIFO 共用一个所有者。A 为空，由绑定协作 worker 等可读；B 已满，另一 worker 等可写。两者使用不同集合且没有截止时间。按 ID 和 dispatch 次数核实 parked → ready → exited、blocked 计数及独占 join，不用轮询代替阻塞。一次退役 owner 唤醒两者，逐端 close 只唤醒对应等待者。等待的事件源关闭而集合仍开时，结果是 OK + 原事件源的 SOURCE_CLOSED，不是 EOF、集合 CLOSED 或排队成功。

只退役 B 的发送身份，B 原接收者仍按序排空 8 条，A 不被唤醒。端点关闭或 owner 退役则按既定契约清空相应旧 FIFO。另占其余 6 个端点槽以强制存储复用；新端点显式获取独立授权。旧任务无法借原普通句柄消费新代消息或提交新消息。未验证用户进程通信、SMP、真机或通用服务故障恢复，S3-IPC / S3-EVENT 仍未结项。

## 宿主（17:08:48–52 UTC）

Debian 13.7 x86-64 容器、glibc 2.41、Rust 1.85.1、GCC 14.2.0。外置 `bash run.sh <checkout> trial01`：对 ipc、event_set、sched_policy、sync、clock、timer 运行 `rustc --edition=2021 --crate-type=lib --emit=obj -C panic=abort -C opt-level=2`，启用 os_ipc_events、os_ipc_writable、os_ipc_recv_worker、os_ipc_discovery、os_worker_events；`gcc -std=c17 -O2 -fsanitize=undefined -fno-sanitize-recover=all` 链接 scheduler.c 和夹具。仅替代 HAL 切栈（glibc ucontext）、内存分配、IRQ 标记、固定 tick 和诊断。控制线程在另一栈确认等待尚未返回。

5 组各 64 轮，覆盖两种关闭顺序、8 个 FIFO 起点、两个端点原短名重新登记，以及集合在等待恢复前被关闭并复用。合计 640 次真实挂起与回收、2,112 次上下文切换；448 次 SOURCE_CLOSED、128 次集合 CLOSED 优先、64 次正常 READABLE。仅退役发送身份后共排空 B 的 512 条，向 A 正常发消息才唤醒其接收者，另有 640 条新代消息全部按预期交付。旧收 256、旧发 320 次 STALE，收尾无残留 worker。执行 `UBSAN_OPTIONS=halt_on_error=1 timeout 15s ./test`，首轮通过，C 侧 UBSan 未报错。

## Live 静态核对（17:13:14–17:14:03 UTC）

Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、GNU Make 4.4.1。固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，离线核验 11 项。逐个核验 313 个源码文件。共用参数 `nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 IPC_RECV_WORKER=1 IPC_WRITABLE=1 EARLY_RUN=0 EXT4_RUN_SAMPLE=0`，依次执行 `tools`、`-f Makefile -f ../stock.mk tf-list build/live/BOOTX64.EFI build/meridian-bios.img`、`-f Makefile -f ../probe.mk tf-list build/live/BOOTX64.EFI` 和 `-f Makefile -f ../probe.mk iso`。附加 makefile 在仓外，仅为 Live 的 main.c 编译一份带测试调用者的入口。只在调度初始化后调用既有接口，不替换等待、唤醒、调度或 IPC 实现。

同参数原版 Live 1,020,928 B；受测入口版 1,024,000 B，原 BIOS 上限下余 7,680 B。79 项 Live 链接输入中 78 项不变，普通安装 PE 与 payload 也不变。只生成一张 20,269,056 B 的 ISO；经 xorriso 提取，直接 EFI、El Torito ESP 内 EFI（fsck.fat -n、mcopy）与 Legacy 光盘偏移 18,432 处均逐字匹配受测 PE。

## 双固件 Live（17:18:17–26 UTC）

通过，首轮 2/2。外置 `timeout -k 8s 280s nice -n19 python3 -B -u runner.py <固定资源目录>`，按 ISO 与执行器摘要锁定输入，独占串行启动 SeaBIOS、OVMF，每台限 125 秒，首失败即止。QEMU 10.0.13，关键参数 `-machine q35,accel=tcg -smp 1 -m 256M -nodefaults -device VGA -nic none -drive if=none,id=meridianboot,format=raw,readonly=on,file=<ISO> -device ide-cd,bus=ide.0,drive=meridianboot,bootindex=1`。无硬盘；OVMF 代码只读，变量用私有临时覆盖层。

两台各做 3 例：同一 owner 退场、先关 A 再关 B、只退役 B 的 SEND 再退役 owner。最后一例先见 B 单独退出，原接收者按序读完 B，A 此后才被唤醒。每台各 6 个 worker 确认挂起、唤醒、退出并回收，旧句柄 6 次 STALE，新代消息 6 条由新授权各取一次。反向关闭与集合关闭优先级仅做宿主对照。

串口关键行（两台一致，按场景摘录）：

```text
IPL retire owner
IPL parked/parked
IPL ready/ready
IPL close one then other
IPL ready/parked
IPL retire SEND
IPL parked/ready
IPL parked/exited
IPL SEND drain=8 FIFO
IPL SOURCE_CLOSED=2 STALE=2 joined=2 fresh-read=2 blocked=0
IPL PASS 3 cases, 6 parked, 6 joined
SCHED cooperative reclaimed=6
```

两台均进入 RAMFS，COM1 `hostname` 返回 `meridian`，PS/2 输入 `ps` 只见 console 和 idle；QMP 取得并校验 PNG 尺寸与配色，仅记摘要。开机至核对完成，光盘读量分别为 1,050,624 / 1,181,696 B；两次采样的写字节、写次数、flush 次数均为 0。COM1 `shutdown` 后两台均正常退出，介质 SHA-256 不变。本批不替代默认配置、USB、安装或全量启动回归。
