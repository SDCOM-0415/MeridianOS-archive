# 3A-2 / 3A-4：双开时钟查询和服务重试的 BIOS 容量复核

2026-12-24 UTC，本地 x86-64 Linux 容器。源 6884e8db6d4d45b44d4595008272e15eada90236，tree 5861fedbaf8a15b97a724ce3290526132f94c5b8，父 98d2166bb10d69d1e4d11c518c73eb93fb9cd333。仅 Makefile：同时启用两个选项时让 ipc.rs 私有使用 -C opt-level=s，不更改功能、默认值、镜像上限或公共头。

- 父版本真实构建失败：安装 PE 483,328 B，Live 1,032,192 B，比 1,031,680 B 上限大 512 B。候选分别为 479,744 / 1,025,024 B，Live 余 6,656 B。ipc.rs.obj 的 size 文本计数 7,910→4,654 B，BSS 5,832 B 不变。主构建、check（含 23 项工具测试）、ISO、USB 均通过。
- 首轮比较全部已定义全局符号失败：新增 2 个 Rust core::iter::zip 编译器辅助符号；14 个 IPC C ABI 名称与 8 个未定义依赖均一致。首轮开关脚本错误比较单查询和默认对象（前者原已多 recv_worker）；改为各与父版同配置比较，默认、单查询、单策略 IPC 对象及配置逐字相同，6 次切换后双开与干净构建相同。两目录 make -n 差异仅 PYTHONPATH；同路径重做，前三组整份计划逐字相同，双开 316 行只有 ipc.rs 增加优化参数。仅覆盖上述四种配置。
- 宿主实接 IPC、事件集、时钟、计时器、策略与查询，控制时间和调度。C 用 ASan/UBSan，未启用 LSan；Rust 未插桩。16,384 项双 VT 对照、99/100 与 2999/3000 边界、迟到回执、超时与取消均通过。10,129 次启动与回收配平，计时器无残留。
- **成本**：同一宿主模型取消插桩，仅切换 IPC 优化。按 ABBA 与 BAAB 交替，4 次预热剔除后各 24 次，52 次输出完全一致。按子进程用户态和系统态 CPU 之和，整轮中位数 21.715→30.628 ms（+41.0%）；范围重叠。不是单请求性能，也未作客机 O2/s 对照，不能据此宣称无性能回退。

## 构建与执行

构建工具固定 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da。第 1 行在干净源树执行。其余为本地外部夹具命令记录，非主仓目标；只附文本摘要，不附夹具、原始日志、图片或二进制。

```sh
nice -n 19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 IPC_CLOCK_QUERY=1 SERVICE_RETRY_POLICY=1 all check iso usb
bash tools/paired.sh; bash tools/identical.sh
bash tools/host.sh fit1 s ipc s; bash tools/bench.sh fit1
bash tools/fixture.sh fit1-combo fit1-probe
MERIDIAN_VM_WINDOW=approved CHECK_CANDIDATE=fit1 bash tools/window.sh window1 probe-bios-ordinary-1 probe-uefi-ordinary-1 combo-bios-iso-1 combo-uefi-iso-1
python3 -B tools/post.py
```

10:11:29–10:12:27 UTC，Q35/TCG、1 vCPU、256 MiB、无网卡，SeaBIOS 和 OVMF 均串行跑 1 次外部探针普通盘和 1 次未改入口的正式双开 ISO，4/4 一次通过。每轮 23 项 TTY 检查、5 次单调时钟采样，覆盖无效输入、重复请求、VT2 键盘、取消和恢复。启动与测试盘写操作、写字节、flush 全零；构建摘要未变。逐帧复查 20 张截图像素和 PNG 摘要，双固件正式 ISO 的 VT2 均显示 pending、应答、idle。仅记录两个关键画面散列。

外部探针普通 PE 481,792 B，替换启动测试入口，9 个相关产品对象与正式版逐字一致。占用 3/4 真实事件集触发失败，回滚后立即重试被拒，另一 VT 可用，等 100 PIT ticks 无自动启动，明确重试成功，再交替 512 次。每固件 6,711 项断言、514 次成功、共 1,028 次让出 CPU，最多 2 次/请求。SeaBIOS/OVMF 单请求最多 3/1 PIT ticks，空闲页各回到初值。该夹具非发行镜像，不等于通用服务重启或 3A 验收；未在本提交另跑 USB、默认 smoke、真机。

环境：
- Linux x86_64
- rustc 1.85.1 (4eb161250 2025-03-15)
- Debian clang version 19.1.7 (3+b1)
- gcc (Debian 14.2.0-19) 14.2.0
- Debian LLD 19.1.7 (compatible with GNU linkers)
- GNU Make 4.4.1
- QEMU emulator version 10.0.13 (Debian 1:10.0.13+ds-0+deb13u1)
