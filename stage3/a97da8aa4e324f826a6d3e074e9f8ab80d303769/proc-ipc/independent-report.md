# 3A-2：内核观察早期退出与 IPC 身份退役

2026-12-23。受测提交 `d49db3e2b6c6f6de7f740572fac4777630ae95e6`，树 `8fc0ce53ea76e9e34625572854a0e3c8dfab4079`，父提交 `34a2cf2eda10f99dc2ae349b5a53b04c832f7bde`（已推基线的本地等价）。本包只证明该树；如另行集成，使用外层主仓 SHA 和集成复测。未推送、打标签、发版或触发远程 CI。

仅 `EARLY_RUN=1` 尝试运行内置可信 ELF；默认关闭。与此同时可用的内核 IPC 用于可信启动观察者收取 C 内核代码代送的退出摘要，而不是两个样本互相通信。每条记录的独立发送身份仅由内核保管。恢复控制台栈与内核根后授予一条发送权限、提交固定 24 字节摘要，立即退役发送身份。观察者随后排空 FIFO，确认发送权限已不在、内容与权威账本匹配，最后退役观察身份和端点；进程地址空间回收仍遵循原账本。观察者或样本身份不足、无法绑定授权或者投递失败，只影响通知。没有公开 syscall、用户态令牌、任意 ELF、进程调度或用户态 IPC，不关闭 S3-PROC/S3-IPC。

## 实测和限制

- `build/{run,default,noipc}.log`：三组干净构建 `make all check iso live-usb`、产物 SHA-256 与双链 `make smoke`；包含原 TTY、调度、PIT、PS/2、串口、Virtio 检查。末尾独立的内核 CPL0 #UD panic 是原 smoke 故意触发，不是用户进程失败。默认不启动 Ring 3 或创建观察者；裁掉 IPC 时只用退出账本。
- `guest/`：普通/Live、默认和 IPC 裁剪四组，每组各在 SeaBIOS 与 OVMF 实测。QEMU CPL3 原生记录确认两个私有 CR3 和各自退出；观察结果仅包含进程 ID，不输出 IPC 令牌。进入 TTY 后以 QMP 确认内核根、无用户分支、关闭 DPL3 门、RSP0=0，验证 `whoami/sched/mem/shutdown` 与实拍画面。
- `fixtures/`：夹具另在临时源码导出构建，保留补丁和哈希。首样本故意触发 #UD 后仍观察到故障摘要、退役身份，第二个原始样本正常退出；另分别占用 14 个主体槽使第二个注册失败，以及占满 8 个端点使观察端点无法建立，均按账本继续。在两个固件上逐案用旧 token 得到过期结果，并复核全部 16 个主体与 8 个端点槽可重新分配。
- `host/host.log`：真实 Rust IPC 及退出记录、真实 C 桥接，替换 VM/HAL；ASan、UBSan 监测 C 对象，Rust 未插桩，LSan 关闭。11 案覆盖正常、跳过、早期映射拒绝、观察者/样本注册不足、端点耗尽、收发授权失败，以及首条/次条发送返回 FULL。新建私有端点最多有两条摘要，正常容量 8，故队列 FULL 使用宿主故障注入，不声称 QEMU 自然填满该私有队列。
- `host/ipc-legacy.log`：复跑既有 IPC 宿主套件（含自然填满队列与 2,048 轮生命周期）。Rust IPC 实现和头与父提交逐字节相同。首次 QEMU 直接测试捕获旧 Makefile 已链接 Rust IPC、C 却看不到宏；失败串口、截图与因此失败的夹具编译都在 `failed/`。改为开关就绪后展开 C 宏，六种构建组合只新增 `OS_IPC_ENDPOINTS=0/1`，以前宏的名字、数值、顺序均不变。最终裁剪构建连符号也不存在。修正后首轮并行 smoke 中启用和裁剪配置的 OVMF 曾在 90 秒内未到达启动横幅，失败原始日志见 `failed/smoke-overlap/`；不改源码、构建产物或 pinned 超时，等并行测试退场后顺序重跑。
- QEMU 10.0.13，Q35、单核 TCG、256 MiB、无网络，不接触宿主物理盘。SeaBIOS VBE 1024×768，OVMF GOP 1280×800。未测真机、KVM、SMP 或 USB 实际启动。

## 复现

解包执行 `sha256sum -c CONTENTS.sha256` 和 `python3 -B tools/audit.py`。从干净源码根执行 `bash "$E/tools/clean.sh" "$OUT"` 后再执行 `bash "$E/tools/extra.sh" "$OUT" "$FIX"`。E 为解包目录，OUT 为主仓外的空输出目录，FIX 为独立夹具导出共同前缀；clean.sh 可选第二参数为已预取的固定 Raw 工具缓存，项目自身仍逐文件校验。需要项目工具链、Pillow 与匹配的 OVMF 固件。记录地址和 PIT 次数不作为其他执行的固定值。
