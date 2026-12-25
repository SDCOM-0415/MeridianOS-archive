# 3A-1 / S3-MEM：分配自检缺第二页时归还第一页

2026-12-25 UTC，公开源码 `a4056773be52a3ec32ea9e29ece5aee47e4631ff`，测试树 `ca0579bdd7285ff3af4091ef36862386f37e9831`。对照 `87fb23dd56caa2fd287d09cf5d5d5e3f26472c05`。只有 `src/kernel/memory.c` 的启动分配自检改变：取得第一页但第二次分配失败时，立即使用原有归还接口释放它，仍返回失败。没有改正常启动判据、主流程遇到自检失败后的停止策略、分页、权限或正常内存分配协议。原有生产调用点只在启动，不能把它说成已有系统在正常运行中持续泄漏。

## 宿主实际对照

GCC 14.2.0，C17、`-O2 -no-pie -Wall -Wextra -Werror -fsanitize=address,undefined -fno-sanitize-recover=all` 编译原版及候选 `memory.c` 和仓外二页静态夹具；同一个真实公开自检入口，顺序保留页后让 2、0、1 页可用。仓外执行 `nice -n19 bash run-host.sh`。旧版独立进程 2→2 成功、0→0 失败、1→0 失败，检测到后一例的首页没有归还。候选独立进程 256 轮共 768 次，2→2 成功、0→0 失败、1→1 失败；释放临时占位后始终恢复两页。未断言页不足应让启动继续。

## 构建与双固件

缓存工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，固定 `nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`；默认和 `RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1` 两个干净构建均通过，各 5 个 C 测试和 23 个 Python 测试。默认 BIOS Live 1,019,904 B，余 11,776 B；紧布局 1,031,680 B，余 0 B，限制不变。启动脚本初次静态检查误把已知父树作为父提交比较，未取锁、未开客机；只更正该检查后才执行。

03:24:40 UTC 起，原版默认 ISO 在 Q35 TCG 1 核 256 MiB 下 SeaBIOS→OVMF 两台均首轮通过。无网络及硬盘，只有只读启动光盘；UEFI 使用隔离的私有固件变量快照。看到 `MM: self-test passed`、正常 RAMFS 提示、`version` 和 `mem` 页数输出；实际两张 PNG 目视通过，只留摘要。光盘读数关机前与启动后相同（1,046,528 B / 1,181,696 B），写入字节、次数和 flush 均为 0；都正常退出，ISO 无改变。来宾只验正常路径，不把单页失败的宿主结果算作 QEMU 或真机验证。未运行紧布局客机，不代表 S3-MEM 或 3A 已验收。
