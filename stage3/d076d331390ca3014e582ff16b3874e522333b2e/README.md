# 3A-1：4 GiB 以上物理页分配增量
- 测试日期：2026-12-23（UTC+08）；主仓源码 `d076d331390ca3014e582ff16b3874e522333b2e`，树 `8e2cc73729471abef4e7bc774be3f0a14ce080dd`，基线 `b03aed157d630867158c2191c31c06d17d51073d`。本地提交封装不同，Git 树逐 SHA 核对相同。
- Debian 13 独立容器，Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、QEMU 10.0.13 q35 单核 TCG，OVMF/SeaBIOS，未接宿主盘；工具锁定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。
- 干净构建 `make all check iso`：既有宿主测试、23 项 Python 测试、EFI/Legacy 构建及双条目 ISO 目录验证通过。环境初次缺 Clang 资源头和 xorriso 依赖，补齐后通过，保留失败与重试日志。
- `make smoke` 在 256 MiB UEFI/Legacy 通过；在 4608 MiB 用 `QEMU=/path/to/qemu-high-memory.py make smoke` 同一套测试再次通过。两条固件把 655360 个高页交给分配器，启动自测实际写入、读回和释放一页，低内存和盘/键盘/TTY 回归也通过。手动命令末尾曾在 COM2 查早期启动消息，导致附加 grep 退出非零；标记实际在 COM1，两份原始串口均可核查。
- 宿主边界：`cc -no-pie -std=c17 -D_GNU_SOURCE -Wall -Wextra -Werror -fsanitize=undefined -Iinclude physical-zones.c src/kernel/memory.c -o /tmp/physical-zones && /tmp/physical-zones`。覆盖保留区重叠、容量上界、高区分配启动门控、耗尽/释放、保留页拒绝、坏描述符和实际映射的高页写读。初次加入 ASan 后，模拟物理地址落进 ASan 影子布局；同一测试去掉 ASan 保留 UBSan 后通过。
- `*-4608.png` 来自 QMP 实际帧缓冲；`*-com1.log` 为 4608 MiB 启动串口。其余日志、复现脚本见压缩包。ISO 独立冷启动额外证据在包内另列。
- 本次仅支持 16 GiB 以下物理地址范围内的高页及旧引导区回归，不包括完整虚拟地址管理、页保护、IOMMU/SMP 或实机；S3-MEM 里程碑不勾整项。
