# 3A-1：带范围与对齐约束的连续物理页
- 日期：2026-12-23（UTC+08）；GitHub 主仓 `ffe051e2d142423dc04d6f8b4ba28a83ed3d4fd1`，与验证源码树 `7b0eb3a8e14107ce0d087bd137dd2e674b12e7b2` 一致。基线 `062c560e7544077f1a0cffb1ccd3153d95b750d8`。
- 独立 Debian 13 容器，Clang/LLD 19.1.7、Rust 1.85.1、QEMU 10.0.13 q35/TCG 无 KVM，OVMF GOP 1280×800 / SeaBIOS VBE 1024×768。工具锁定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。
- `make BUILD=/tmp/m3-runs/core -j5 all check`、`make BUILD=/tmp/m3-runs/core smoke` 均通过，23 个既有 Python 用例与宿主自动化均通过。
- `cc -O2 -std=c17 -g -Wall -Wextra -Werror -Iinclude -fsanitize=address,undefined allocator.c src/kernel/memory.c -o /tmp/run-test; ASAN_OPTIONS=detect_leaks=0 /tmp/run-test`：120000 步确定性压力，验证分配结果、空闲计数、最大空闲段、无效/跨分配释放、双重释放与超限拒绝。分配成功 28040 次，找不到适配区间 63935 次。
- 在临时工作树运行 `python3 probe-inject.py` 插入专用验收探针，`make BUILD=/tmp/m3-runs/probe-build -j5 all iso`，`python3 qemu-probe.py /tmp/m3-runs/probe-build uefi /tmp/m3-runs/uefi` 和 bios 对应命令。每条固件在 4608 MiB ISO 冷启动、从 4 GiB 以下和以上各申请 8 页（64 KiB 对齐），每页实际写入读回，验证部分、重复和类型不匹配的释放被拒绝，最终完整释放且空闲空间恢复。成功标记 `PAGERUN:` 在 COM1，截图是对应 ISO 的真实 Shell 画面；探针没有提交主仓。
- 不宣称内核虚拟连续分配、Slab 或 DMA 映射已完成。本批未升级工具锁定，不打 tag、不发版、不手动触发 CI。源码、原始日志和复测脚本对应见压缩包。
