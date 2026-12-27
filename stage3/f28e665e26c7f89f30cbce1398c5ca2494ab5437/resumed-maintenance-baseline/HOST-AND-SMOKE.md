# 3A 续做：默认维护模式对照基线

2026-12-27 UTC。源提交 `f28e665e26c7f89f30cbce1398c5ca2494ab5437`（树 `10c16068a22bd5528895d66d59799dff0db2b706`）。干净 Git 树，无构建缓存。脚本固定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，由主仓 Makefile 逐文件校验。

- x86-64 Linux 容器，Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、GCC 14.2.0。QEMU 10.0.13，q35/TCG，单核 256 MiB，网络关闭。只用私有启动介质与仓库生成的 2 MiB Virtio 测试盘副本。不接宿主真实磁盘、安装 ROOT 或 HOME。
- `make -j2 all check` 通过：EFI 476160 B、BIOS 1048576 B、测试盘 2097152 B、五个宿主测试程序、23 个 Python 用例。
- 第一次启动时，Make 的同名 `QEMU` 值被脚本当成可执行文件名，返回 FileNotFoundError，没有启动来宾。修正为在 Make 的 smoke 启动器命令内使用 `env QEMU=<本地离线隔离启动器>` 后，`make -j1 smoke` 两条链依次通过。无源码、测试盘或来宾时限调整。
- OVMF 1280×800 GOP / SeaBIOS 1024×768 VBE 均通过冷启动、重置、PIT、VT 工作目录隔离、串口与标准诊断。实采截图各一张，均可见 `SCHED demo PASS` 与 `VIRTIO-BLK: PASS lba=2 bytes=512 write/read/compare/restore`。两个私有测试盘在结束时均逐字节恢复。
- 对照基线是默认维护模式，未覆安装根卷、持久账户、普通用户登录或重启后 HOME 持久化，不计 3A 路线图勾选。

## 完整日志 SHA256（仅保留摘要）
```
7a5422446e83e6df048959c96ba983fcd0d9a450196a94727bc477d4b7af78aa  build-check.log
46e474d513c234c667560df6d8ff3b7cfaad54d97d0c740e5f74d142f70c8ce2  baseline-launch-failed.log
bf0e1b3f564194129abc8b9221904fbd2651b2634feb8a14d1c00af16f8b980d  baseline-smoke.log
6869e6fae9447a27d27b326fb18802ecd3ca77d2b6487f677dae29cae1c21499  build/qemu-bios-serial.log
7471bc88469775d381b55f1463c278cb7c06644665c73d488a6d4718e2b21463  build/qemu-serial.log
6b7a15c866745b627f540e61b81090c6ec7c71d0f8cd03df4bc4bd4925ae0a07  build/qemu-bios-kernel.log
358d35537715802db74094891bda1ef4e263cdd1f5aa2977a102a9fa12eab8b7  build/qemu-kernel.log
26e7df953edac76876cd66bedd867869ed9595e190edf6c29b030a9ac420963e  build/qemu-bios-qmp.log
f5ef912656a84587c2f3a148c80d465bc48ed2af05f34dfb607fc04008016b06  build/qemu-qmp.log
0cff0596d6b26e44d1f159f05a532602cdf1a05a1692a514369f0cdf30773078  build/qemu-bios-launch.log
73a8427697d2049b47c2c3ed2c8e5f6a38d3ebbb746886ba981b403d4e43af6b  build/qemu-launch.log
```
