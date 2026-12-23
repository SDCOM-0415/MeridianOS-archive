# Meridian OS 3A-2：可选的维护终端 IPC 时钟查询

正式精确父 `5a461d9f8b346aceedd50556803ea8487feec8d5` / tree `dd407c58b4fde4c44d754bf4b5a3697139d9f778`，候选 `cdaa3b77e52db454a9f6be2b71c838907034553a` / tree `59e71b5d43c5e475fef5a7ea568e1a778b7718bc`。固定工具和实际测试环境见 records/environment.log（本地 2026-12-23 UTC、单核 256 MiB Q35 TCG，SeaBIOS/OVMF；无真机/KVM）。

- 默认关闭 `IPC_CLOCK_QUERY=0`。手动启用后仅维护 TTY 可调用 `ipc-clock begin|status|cancel`。只有一个在途请求，由发起 VT 单次收取或取消；请求和回复是固定长度单调代次及 64 位样本，两条独立私有内核 FIFO。协作 worker 真实等待请求事件并独立采样，控制台将回复读出再显示，不以 `uptime` 或共享引用代替。旧 uptime 和终端服务泵不变，普通轮询无主动字符串输出。无进程、用户 ABI、文件、网络、外部服务、时钟设置或 3B，不勾 3A-2。
- 30 个 PIT tick 为硬请求期限，迟到应答即使已经排队也不交出；发起者可以取消，晚收取的已验样本保留约 30 秒。发送、读取和事件按方向授权；退出须先得到对于当前优先级为 0 工作线程的确定结束事实，再 join、归还资源。初始容量不足闭合回滚。极端回收错误隔离单槽，不声称从任意内核故障恢复。
- 宿主实际 Rust IPC/EventSet 及 C 控制器，UBSan 外置协作调度模型 87,642 断言、1,508 次真实 EventSet wait 代码进入模型 park、1,506 次 worker 专用采样、1,509 次已退出后的 join。覆盖 IPC 和 EventSet 池耗尽、错代次/跨 VT、关闭中取消、晚应答、收据过期、创建及绑定失败、资源全池反复可回收。第一次宿主运行发现重复 begin 不应推进旧请求，保留源码及失败。
- 精确父/默认/开启/裁剪 clean all/check/iso/usb，20 个实际介质载荷。开启初稿 Live 1,031,680 B（原限零余量，未启动）；仅本轮新增控制器使用局部 Clang -Oz 后正式 Live 1,030,144 B（余 1,536）；普通 482,304 B。默认持续为普通 477,696 与 Live 1,020,928 B，代码布局与父相同，只有 CodeView/嵌入校验差异。裁剪 Live 1,006,592 B。外置时序夹具 Live 1,031,168 B（余 512），不是产品且未叠加 GPT/PTY 调试开关。
- 两固件各一次未插桩真命令和一次外置时序夹具。未插桩验证七次回复和已回收线程、状态仅一次、不同 VT 读/取消被拒、COM1/PS2、旧 `uptime`、拒绝任意参数及夹具命令。外置仅延迟控制台送请求或取应答，不模拟时钟与调度：真实 `threads` 显示 PARKED，唤醒后应答；终端仍可工作；活动取消；实际 worker 已 EXITED 且应答 FIFO 深度为 1，PIT 超时后深度归零无样本，再请求成功。专项无资料盘；只读光盘 SHA 前后一致，QMP 操作窗口无新增读、写或 flush。另 16 实际未插桩 ISO/USB 冷启及 4 原版 smoke，旧 smoke 写后复原合成盘不得算作只读专项。

## 复验

1. 带固定 SHA 校验工具，在正式父和候选各独立 BUILD 运行 `make -j3 [IPC_CLOCK_QUERY=1|IPC_ENDPOINTS=0] all check`、`make -j2 [...] iso usb`，用下列脚本及 tools/compare-pe.py、tools/verify-media.sh。独立原版 `make QEMU_ACCEL=tcg [...] smoke-bios` 和 `smoke-uefi`。
2. 在候选根运行包内 `bash /path/to/tools/host.sh <HOST_BUILD>`。这是有模型调度的功能测试，不是真固件；真实环境见第 3 项。
3. 仅在另一个候选 worktree 运行包内 `python3 /path/to/tools/fixture.py`，以 `IPC_CLOCK_QUERY=1` 构建夹具 `make all iso`。使用 `python3 -B tools/guest.py <BUILD> <OUT> <bios|uefi> <stock|fixture>`。原版矩阵用 `python3 -B tools/boot.py <OUT> <固件> <BUILD> <parent|default|enabled|ipc-cut> <iso|usb>`。日志仅脱敏绝对路径，图片为实际 QMP 帧。
4. 解包复核：`sha256sum -c SHA256SUMS`，并 `python3 tools/audit.py .`。
