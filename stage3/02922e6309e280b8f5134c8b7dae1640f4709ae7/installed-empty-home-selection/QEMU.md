# 默认双固件回归：独立 HOME 探测修订

2026-12-28（UTC+8）。主仓修订见本目录的完整提交 SHA，基线 `3a87435564c8e99c1af4a6e1b1e8254ca357b66f`，候选树 `fc08f7be196472b3e58755d797cfa166874ada08`。从两份干净的公开源码构建默认镜像；新部署私有探测器没有接入默认固件来宾，不把此次 smoke 当作已安装 HOME 的验证。

- x86-64 Linux 隔离容器，QEMU 10.0.13，q35、1 vCPU、256 MiB、无网络、无宿主盘。无 /dev/kvm，两固件 QMP 分别证实 TCG。SeaBIOS 使用临时 BIOS raw 副本；OVMF 使用临时 ESP 和配套变量副本；Virtio 盘为临时可重建 fixture。
- Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、Python 3.13.5；Makefile 核对 11 项固定工具（存档 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`）。
- 复现：`make -j4 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check`；设置本机匹配 OVMF CODE/VARS，再执行 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 -k smoke`。
- 结果：基线和候选宿主均通过 5 个测试程序及 23 个 Python 测试。候选实际 SeaBIOS、OVMF 均通过冷启动、重置、控制台、PS/2、PIT、线程调度、Virtio 读写比对并恢复、TTY 目录隔离与截图恢复、串口、echo、Ctrl+C、raw 及隔离异常测试。
- 基线和候选的默认 EFI 文件并非字节完全一致：全部 **7 个差异字节** 均处于 RSDS/CodeView 调试 GUID。同一处 PE 字节是 BIOS raw 的全部差异，stage2 无差异。默认 PE 的 `.text`、`.data`、`.early`、`.reloc` 和受控测试盘逐字节一致；`.rdata` 的差异只来自上述调试字段。

[SeaBIOS 实际截图](bios.png)（1024×768）和 [OVMF 实际截图](uefi.png)（1280×800）仅展示默认系统维护台。两固件串口均有：

```text
QEMU accelerator (verified): tcg
SCHED demo PASS
VIRTIO-BLK: PASS lba=2 bytes=512 write/read/compare/restore
```

**未验证**独立 HOME 真实挂载、发布、服务首读或登录。另见 [宿主边界核对](HOST.md)。不勾选路线图。

全量日志和产物仅留 SHA-256：

```text
35b89dbbe47308b4e5857ca8bd9a79151e44b8d0a9f5e9521c2e2355d1750131  base-default-build.log
c2749eea1af603ce6eb069a8b770645dbf4d60d6315f6fd42826befedfdf9cf2  default-build.log
ede0a183db6aba672c7a005cb1b96609d5a4e656dcf1e99fe13f41e5fadd6ded  smoke.log
73a8427697d2049b47c2c3ed2c8e5f6a38d3ebbb746886ba981b403d4e43af6b  build/qemu-launch.log
8905f9f324765e713581923ce40d231c96fb6c6f75a1c55f79bfe8d0973809ee  build/qemu-serial.log
358d35537715802db74094891bda1ef4e263cdd1f5aa2977a102a9fa12eab8b7  build/qemu-kernel.log
8972d61ad715cd6159cde78cae36ca9cd0fe5f658db577bd04c346021d441b9d  build/qemu-qmp.log
273dba3bd120748e0ff10caaf3e38bb5f810be3e62772ea7c03bee4311344813  build/qemu-stderr.log
0cff0596d6b26e44d1f159f05a532602cdf1a05a1692a514369f0cdf30773078  build/qemu-bios-launch.log
5426d00d821bf15f36a053284d2073085078ab05ea9c13b5d7c14cdc88b9f12d  build/qemu-bios-serial.log
6b7a15c866745b627f540e61b81090c6ec7c71d0f8cd03df4bc4bd4925ae0a07  build/qemu-bios-kernel.log
e33765ddc0e76d4517088ca0f6cbe20e719808d2d9ce64848e4633b9fc49e7a0  build/qemu-bios-qmp.log
485417a2afcbfe7fc6be5ea4fd4c05a48d1897362b5562023504e2fdecd1ea0c  build/qemu-bios-stderr.log
fab82cdd8fb9b5bfd4ed5a0681b5f3aa0b9ddc9cdb3d74cbd84b737ed968d07c  build/esp/EFI/BOOT/BOOTX64.EFI
bef8dbcfff964e1d1aed27f1895eac342d42e95f6adcf848c9c6c061b4fa90df  build/meridian-bios.img
df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597  build/virtio-test.img
cd244badea63da1131948c03ab0baf052c3bd345cd1832d1ccd2a1367a90201d  bios.png
589b1ea561879908a26788836f6adb7a5389b6462fb54cb78ce38a70221c625c  uefi.png
```
