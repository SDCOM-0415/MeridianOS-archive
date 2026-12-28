# 默认维护镜像双固件回归

- 日期：2026-12-28，09:00–09:01（UTC+8）
- 主仓：`ec2cc2be516490e941bee31fadd8962382aec599`，干净检出，默认功能开关。未修改主仓。
- 工具：存档仓 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，Makefile 校验全部 11 个输入文件。Clang/LLD 19.1.7，Rust 1.85.1，NASM 2.16.03，Python 3.13.5。
- 环境：隔离 Linux 容器，QEMU 10.0.13，x86-64 q35、1 vCPU、256 MiB、无网络；无 `/dev/kvm`，QMP 证实两个来宾均为 TCG。SeaBIOS 走私有 BIOS raw 镜像副本；OVMF 走私有 ESP 和变量存储副本；以可重建的 virtio 测试盘副本验证 I/O。未接宿主磁盘。
- 命令：`make -j4 BUILD=<临时构建目录> all check`；将本地 QEMU 启动包装器（仅指定其固件搜索目录）加入 PATH，设置匹配 OVMF CODE/VARS，再执行 `make -j1 BUILD=<同一目录> -k smoke`。
- 结果：默认构建、5 项宿主测试程序及 23 个 Python 测试通过；双固件冷启动及 reset、页/堆与 PCI、真实 PS/2、PIT、合作线程调度、virtio 读写比对并逐字节恢复、TTY 和目录隔离、画面恢复、串口及 raw/echo/Ctrl+C、隔离的 #UD 异常测试通过。
- 首次调用失败：将包装器通过环境变量 `QEMU` 传给 Make，Make 的同名配方值被导出给 Python 作为模拟器文件名，两个固件均在启动进程前报 `FileNotFoundError`，无来宾执行。取消该变量、改用 PATH 后重新执行整个双固件矩阵并通过。退出后 stderr 的 SIGTERM 来自宿主测试程序清理。
- 截图：[SeaBIOS VBE](bios.png)（1024×768）、[OVMF GOP](uefi.png)（1280×800）。实际 QMP 帧缓冲转换，不包含原始 PPM。
- **范围限制：**此批只回归既有默认维护入口。没有启动带初始授权的真实已部署系统；未验收根卷切换、首次挂载服务读取、普通用户抢占/WAIT/IPC、登录、原生 Shell 或 HOME 冷重启持久化。没有新增路线图勾选。

复核关键输出（两个固件均有）：

```text
QEMU accelerator (verified): tcg
SCHED demo PASS
VIRTIO-BLK: PASS lba=2 bytes=512 write/read/compare/restore
```

全量日志与主要构建产物 SHA-256（本仓不存完整日志或二进制构建产物）：

```text
faec6d8b5def5718a51c7fbaced8df5dbba955e766a4a5f522fb5770d88e97f3  mrd-root-dec28-baseline.host.log
5f9ad6bcc17fe86faaa5c36a39538eff7320c7defdb0d196979780c8bfd7e9bc  mrd-root-dec28-baseline.smoke-invocation-failed.log
f9666a1b86c701e42a6d60cdf2b5f3ebf160f8cb59f0990444fe29b686fc766c  mrd-root-dec28-baseline.smoke.log
73a8427697d2049b47c2c3ed2c8e5f6a38d3ebbb746886ba981b403d4e43af6b  qemu-launch.log
992b1efa1bdddd493ed6fe7a6a70594a1c2f17947a7f7c783ae10fd9b47118cd  qemu-serial.log
358d35537715802db74094891bda1ef4e263cdd1f5aa2977a102a9fa12eab8b7  qemu-kernel.log
a7e869888ccde4ee784b179a7bacd718740de343a790b24de6f94aa50801ddc8  qemu-qmp.log
273dba3bd120748e0ff10caaf3e38bb5f810be3e62772ea7c03bee4311344813  qemu-stderr.log
0cff0596d6b26e44d1f159f05a532602cdf1a05a1692a514369f0cdf30773078  qemu-bios-launch.log
ef526535e224a98cf5bc05a01de0dfd1387531b821c1ff5376b1db3a019d148a  qemu-bios-serial.log
6b7a15c866745b627f540e61b81090c6ec7c71d0f8cd03df4bc4bd4925ae0a07  qemu-bios-kernel.log
01fd483ca77ffb368914688946accefd076b8782fbaf992923b7d08b5661a566  qemu-bios-qmp.log
386ec05bc9aee0e334b3b3c27f36a21b866298daf74d947e1aefd9f57f71e3d3  qemu-bios-stderr.log
82a6c246e832c0436d4fde9ebfd8da15031c93477d8b5558aa15349610c53f59  BOOTX64.EFI
e427d8bc917ee2f50f800e0fa16c1c350f369adf7995ba08fcf1d5760c3bc525  meridian-bios.img
df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597  virtio-test.img
2538e326df6e3524f3db698a2404df8e10ed359ec0626c10429d9bb1250957f2  bios.png
404f3d76d3b030bef6c6e39439baf83276a8155b9d6373b8ac77d65d2b721f7c  uefi.png
```
