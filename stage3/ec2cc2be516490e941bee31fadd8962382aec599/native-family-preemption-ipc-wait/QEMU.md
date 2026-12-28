# 内建父子进程：同一子进程抢占、IPC 与 WAIT

- 日期：2026-12-28 09:02–09:04（UTC+8）
- 主仓：`ec2cc2be516490e941bee31fadd8962382aec599`，干净检出、未改源码。工具固定到存档 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，由 Make 校验 11 个文件。
- 环境：独占容器，QEMU 10.0.13，q35/TCG（QMP 验证），1 vCPU、256 MiB；无网络、无宿主磁盘。SeaBIOS 从临时 BIOS raw 副本启动，OVMF 从临时 ESP 和变量副本启动，另用临时 virtio 测试盘；定向实验结束后逐字节核对测试盘未变。
- 构建命令（Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03）：

```sh
make -j4 BUILD=<独立临时目录> PROCESS_TASKS=1 NATIVE_CONTEXT=1 \
  NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_WAIT_DIAG=1 NATIVE_HANDLES=1 \
  NATIVE_WAIT_IPC=1 all
```

- 定向测试：用固定版 `scripts/qemu.py` 的 `arguments`、QMP 与串口工具在同一构建目录运行 SeaBIOS 和 OVMF。两固件各先 `cont` 冷启，再 `system_reset`；每次读到一条完整 `NATIVE: wait parent=` 串口结果，逐字段执行主仓 `docs/native-process.md` 的「组合验收」及「同一子进程的抢占证据」，并等到维护终端提示符。每个固件恰好两条结果，两次均无创建失败、等待错误、超时、迟到或孤儿；第二次从重置前串口末尾开始匹配。此测试不依赖仅适用于默认档的线程回收累计数。
- **定向结果：4/4。** 每轮真实父子不同 PID。子任务在 CPL3 的定时陷入 14–16 次，全部恢复，7–8 次耗尽时间片后实际切换任务。16 B 单向 IPC 已交付，接收和 WAIT 各唤醒一次，两个方向关闭，重复 WAIT 确实拒绝，准确收取正常退出的完整 32 位值。
- **额外尝试失败（保留）：**先在显式诊断档运行未修改的 `make -j1 -k smoke`。两个固件均已运行到诊断与维护 TTY，但标准脚本仍硬编码 `SCHED cooperative reclaimed=4`；这两轮观察值为 `6`（另回收了诊断父子），因此两轮标准 smoke 均停在该断言，后续标准检查不计。未修改 pinned smoke。相同提交的[默认档标准 smoke](../default-dual-firmware-regression/QEMU.md)则双固件通过。
- 截图：[SeaBIOS](bios.png)、[OVMF](uefi.png)。这是诊断完成并进入维护 TTY 的实际画面；抢占、消息和等待数据以串口为准。
- 仅覆盖被明确准入的内建父子。没有覆盖任意程序加载、普通账户或登录会话、已部署根卷服务、HOME 保存，不勾选路线图条目。

关键串口结果：

```text
UEFI cold PASS: NATIVE: wait parent=1 reason=257 exit=2147483650 child=2 calls=9 child-calls=26 wakes=1 result=1 code=2147483650 repeated=1 sent=16 received=16 closes=2 recv-wakes=1 child-timer=16 child-resumed=16 child-preempted=8
UEFI reset PASS: NATIVE: wait parent=1 reason=257 exit=2147483650 child=2 calls=9 child-calls=26 wakes=1 result=1 code=2147483650 repeated=1 sent=16 received=16 closes=2 recv-wakes=1 child-timer=15 child-resumed=15 child-preempted=7
BIOS cold PASS: NATIVE: wait parent=1 reason=257 exit=2147483650 child=2 calls=9 child-calls=24 wakes=1 result=1 code=2147483650 repeated=1 sent=16 received=16 closes=2 recv-wakes=1 child-timer=14 child-resumed=14 child-preempted=7
BIOS reset PASS: NATIVE: wait parent=1 reason=257 exit=2147483650 child=2 calls=9 child-calls=26 wakes=1 result=1 code=2147483650 repeated=1 sent=16 received=16 closes=2 recv-wakes=1 child-timer=15 child-resumed=15 child-preempted=7
```

日志、测试驱动与产物 SHA-256（只存结论与摘要）：

```text
cca18d24667846a0497490343086f77be5c4281a5a827dda5a013111e4ce06d8  mrd-root-dec28-family.build.log
efeda50fc7883cceb408c82e733c1fd5332bf1ba6f6e564b8f05b4ea733fe3f6  mrd-root-dec28-family.smoke.log
3a9f80e07b41b5409aa18306aa87397ac449b2bf02bdcfcd0fd63daa88046e2f  mrd-root-dec28-family.scoped.log
0250aa60bd9e4b3f55901a5b22ef24b1de397c068d29453b20fa2d2718ece00b  qa-family.py
19ea0f0c3cad058e1f78c0cdc91abf86fee2b2210321dc5ce977c83128147cef  qemu-serial.log
60e961e5e8312891c59fbc68f77ca0b689e0f19ddec033bc83d7afd0f35deae8  qemu-kernel.log
3fed718020352cfcd05b493521acbd4a1dffbe7ff70b6becc05103ef9b7c9bd8  qemu-qmp.log
71ff96d9984495a15a88918a774b48a17ba850693ef25b95ca7e9d988fa160b9  qemu-stderr.log
34f93ef79aa04d2558df96dfef840845a204dc747879824267c2163601741448  qemu-bios-serial.log
dd8dd9464ebfe5bc1c4d0d012a5c93f03255757d335d89501cfdb2ee402a34a2  qemu-bios-kernel.log
56739d40b089febb3de91a90564a6056e2968553e1d9a6c48f33bdba1ef6bc21  qemu-bios-qmp.log
449bea2b543a4a927862efae6c745a4f6f1a0120014f1fe6537a147fa6958278  qemu-bios-stderr.log
2e7163040e550a48e0ca2dab9f0adcf57966b397a9e5affe5696b458c04acada  uefi-serial.log
95537846744ec997af9ac48c39f2ab71b3f1ec72f708f743739641b5281f3766  uefi-kernel.log
79db2abf3e6bac8aaa4a084189dcb6f199c5cabcd907390f88f56ffba597e1ca  uefi-qmp.log
132aba8d0d682fa533443e557bd994d8331740ea20cf397f2c3672b819836006  uefi-stderr.log
76988213347b6a37c577c87c29eb87f280f1372d10415ee24fa6a2e08c24f018  bios-serial.log
841067dc6c6448999738826f1e09a61fe8c5967d987931cbaecaf6223b7c2a66  bios-kernel.log
54e1532046fc290720090fe71bbe096a6dddd9c75e952ef30ca47c7d784efbf2  bios-qmp.log
132aba8d0d682fa533443e557bd994d8331740ea20cf397f2c3672b819836006  bios-stderr.log
28d7c65d9b90032d4a153ef92fd7fd689e146f18ebfd93cceb973f2add5ec299  BOOTX64.EFI
ad38fef28ecaa32822be8edbde408b8f5778e38922e28ae235fb2b87f82c61b5  meridian-bios.img
df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597  virtio-test.img
30cc99edd264f7e0b4717d6fef4b383daff32e8866ad03a70af604c7dd9583b5  bios.png
059917169923ce76d00a0ba7a35ef3a3f052268c12a6a66955288539347a25db  uefi.png
```
