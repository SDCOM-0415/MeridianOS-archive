# 阶段 2 验收

- 源码基线：[803b03e](https://github.com/SDCOM-0415/MeridianOS/commit/803b03ef68b6c8038f16c345fc2472c59e22846b)。其后的验收规则更新只有文档变化。
- QEMU 10.0.13，q35，256 MiB，1 vCPU，TCG；UEFI / OVMF（1280×800），Legacy BIOS / SeaBIOS（1024×768）。工具链 Clang/LLD 19.1.7、NASM 2.16.03、Python 3.12。
- `make -j4 all check` 和 `make smoke` 通过（5 个宿主测试程序、16 项 Python 测试和双启动）。常规 smoke 末尾主动触发 #UD，供验证诊断输出；压力测试没有触发异常。
- 长时压力每轮恢复两条未完成命令，提交一条 192 字节超长输入，验证取消、原始字节、调度回收和内存计数；每 16 轮验证一次测试盘读写并恢复内容。

| 路径 | 时长 | 轮次 | 切换 VT | 回收线程 | 磁盘往返 | 空闲/总页数 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| UEFI | 180.09 s | 61 | 244 | 122 | 3 | 52730/52845 |
| BIOS | 182.42 s | 70 | 280 | 140 | 4 | 64675/64809 |

两条链的页数未漂移，测试盘副本在退出后逐字节验证一致，未发生死锁或异常。还原 TTY 前后像素一致由双链 smoke 验证。此结果不覆盖 KVM 硬件、真机或用户态权限隔离。

- [重跑命令](../../stress/README.md)
- [基准双启动 CI](https://github.com/SDCOM-0415/MeridianOS/actions/runs/50635165315)，归档 `meridian-os-x86_64-dual-boot` 保留至 2027-03-20；本目录不依赖临时 CI 构件。
- `images/` 包含 EFI、BIOS 镜像和生成的 2 MiB 测试盘；`logs/` 按启动链区分 COM1、COM2 和压力摘要；`screenshots/` 是实际 QEMU 帧缓冲的无损 PNG。
