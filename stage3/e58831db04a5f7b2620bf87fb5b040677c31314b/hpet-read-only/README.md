# S3-TIME-1 只读 HPET 可行性：正常两固件均未运行

正式源码 e58831db04a5f7b2620bf87fb5b040677c31314b / tree 90b7425b53f6627d855f0813ea4f5d3ff6e9cd6a 未修改。外部 BUILD 按 AGENTS 固定工具执行 `make --jobserver-style=pipe -j2 BUILD=<build> all` 再执行同样参数的 `iso`，随后在固定 q35 / 1 核 / 256 MiB / TCG 上运行 `python3 -B hpet-observe.py <build> <results>`。不读取真机、不从实盘启动。本轮仅可行性，未交付时钟、未改变默认路径、未勾 S3-TIME-1。

| 固件 | QEMU HPET 正常存在 | QEMU `hpet=off` 真实去设备 |
|---|---|---|
| SeaBIOS | VAL_CAP=0x8086a201，64-bit，10,000,000 fs；4 次全为 CFG=0、CNT=0 | QMP 物理 map 无 HPET；未读未知 MMIO |
| OVMF | VAL_CAP=0x8086a201，64-bit，10,000,000 fs；4 次全为 CFG=0、CNT=0 | QMP 物理 map 无 HPET；未读未知 MMIO |

四次均使用原版只读 ISO 启动到真实 TTY，QMP 仅在已知模拟设备存在时执行物理只读寄存器查看，一次约 80 ms 间隔，含 32-bit high/low/high 快照；未更改设备配置、legacy route、比较器、中断路由或页表。观察前后 QMP 读/写/flush 窗口一致，两个镜像前后 SHA-256 相同。每种状态有 QMP、IO/摘要 JSON、TTY framebuffer PNG、串口。断开执行器的首次构建命令没有创建进程或产物，成功重连后的构建/实际观察见日志。

ACPI PM 在常见 24-bit、3.579545 MHz 配置下约 4.69 s 轮回；现有 PIT 故意不弥补关中断丢的 tick，不能拿它证明 PM 不曾额外回绕。用时钟停止位、累积 PIT 工作量或只按相邻值大小猜测，不是高分辨率的独立长期单调参考。

下一可验收切法：在独立一次性虚拟设备/自有固件夹具在内核入口前启用 64-bit 主计数器但保持所有路由/比较器关闭，与本轮原版禁钟及去设备作负例。内核只通过既有每设备判定、单页 RO/UC/NX 观察机制访问经 ACPI 与固件内存视图核验的唯一标准页，不写设备；不拿最初一个非零读数当存活，验证推进；有界报告不可用、运行停止、身份变化、64-bit 倒退和纳秒转换溢出。另一个真机候选是 CPUID 分别证明 invariant TSC 与 0x15 有效硬件比率/晶振，不以名义 CPU 频率猜，待有明确正例。两个方案尚未实现，不承诺任意硬件可用。

技术来源：[ACPI 6.5 硬件定时器](https://uefi.org/specs/ACPI/6.5/04_ACPI_Hardware_Specification.html)、[QEMU v10.0.0 HPET 模型](https://raw.githubusercontent.com/qemu/qemu/v10.0.0/hw/timer/hpet.c)、[Intel SDM](https://www.intel.com/content/www/us/en/developer/articles/technical/intel-sdm.html)。
