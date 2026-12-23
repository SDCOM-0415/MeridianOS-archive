# Meridian OS 3A-1：单核调度忙闲与工作队列快照

- 2026-12-23 UTC，隔离 x86-64 容器。精确源码及 Git 源码树见 source.txt：本地 4db576e17f1ae28075b7b7f169f67dc6b2648dba / 622d5ff818b9143d0341b186b3f03d1bd676ffa2；GitHub 精确父 6ce20dd80296ae5f2e0d73bbddac3f2dabdc2e25 / dc688d43e5b4f8e9586a9685cbc8176bf9b74d88。
- 旧线程 API 已有相对 PIT tick 睡眠、绝对纳秒睡眠、唤醒/取消、加权抢占与有限同步；不再新增同义入口。os_scheduler_load_v1 提供可信内核的有界原子观测：实际进入单核调度钩子的 PIT 样本拆成 idle、console、worker；join 后不丢工作样本。READY、RUNNING、SLEEPING、BLOCKED（park/join）和 EXITED 来自现存工作槽，不把系统线程计入，也不主动执行到期逻辑。64 位总样本饱和不回绕；调用失败清零，不改变调度决策、shell 模块或产物上限。统计不是精确 CPU 利用率、优先级继承或整个 S3-SCHED 的完成标志。
- 宿主测试运行真实 C scheduler.c 与明确 IRQ/切换替身，使用 UBSan，50,000 轮覆盖状态、有效性、30 工作者上限、历史样本以及饱和和 IRQ/未初始化返回。切换/抢占由真实来宾验证。
- 从干净树以验证过的固定工具 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da，先 all/check 再独立 iso/usb；Live PE 1,013,760 B，固定上限 1,031,680 B，余 17,920 B。ISO 主树、El Torito FAT、USB FAT、BIOS CD 与 USB 五处载荷逐字节等于实际 Live PE。
- SeaBIOS 与 OVMF TCG：未插桩原版 smoke 各一次，默认 ISO 与 USB 各独立冷启到 TTY。原版 smoke 常规 Virtio 标记合成盘自检与只读 Live/夹具独立；正式 Live 文件和观察盘两端全摘要一致、QMP 零写或刷盘。
- 真实调度夹具在同一候选独立检出，用默认 ISO，仅外置添加 main.c 钩子。工作线程发布睡眠、停驻和退出未 join；两个异权重计算 worker 都实际被抢占。忙时串口执行 hostname/ps 确认两个内核工作线程名，PS/2 切换 VT 并运行既有命令；join 后历史 worker 数不回退、idle 样本重新增加。双固件共 94 个内核断言，QMP 查盘和帧缓冲，首次真实夹具均过。夹具编译首轮漏了 HAL 声明，错误和恢复动作留档，不进主仓。
- 无真机/KVM/SMP、用户 ABI、进程执行或 3B 验证。不推送、触发 CI、打 tag 或 Release。包内记录外置脚本及真实截图；无镜像、构建缓存或任何实际设备内容。用同一工具链和独立检出运行 reproduce.sh，将包校验后运行 python3 audit.py .。
