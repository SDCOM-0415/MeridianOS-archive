# 整合树复测与 Live 启动回归

2026-12-25 UTC。主仓 `c9e0a0de62f522ec37877a5468a8db49976e0755`，tree `d87cd98aa5eb874575d6ba9e5c751617b2b3d51d`，父提交 `3f7d5de644ca7e15ad90720740a2f5f1fbfb6f6d`。

- 宿主：同 `README.md` 的固定工具、独立干净构建和命令。GCC（C 侧 ASan/UBSan）与 Clang 独立复验通过。每次 4,096 案例、4,098 次模块重载和 RAMFS 导入、8,955 项拒绝、147,544 次查找、21,526 次输出检查，747 个截断前缀均拒绝。
- 三组 clean `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb` 通过。启用 `ACCOUNT_SEED=1`、默认、紧凑组合的 BIOS Live 分别 1,024,000 / 1,019,904 / 1,031,680 字节；上限 1,031,680。默认和紧凑与父树同配置比较，PE / Live PE / Legacy / ISO / USB 分别变化 8 / 20 / 8 / 72 / 40 字节，均为 RSDS 标识或相关 PE、El Torito 校验字段，非逐字节一致。
- Live：QEMU x86-64、q35 TCG / 1 CPU / 256 MiB / `-nic none`，只读 IDE CD-ROM，未连接数据盘；OVMF 使用独立临时变量。各 1 次，SeaBIOS 05:22:06–08 UTC、OVMF 05:22:08–14 UTC。操作 `version`、`whoami`、`hostname`、QMP `screendump`、`shutdown`。运行入口如下（固件、串口与 QMP 参数因用例而定）：

```sh
qemu-system-x86_64 -machine q35,accel=tcg -m 256M -smp 1 -nic none \
  -display none -monitor none -S -qmp stdio -boot strict=on \
  -drive if=none,id=meridianboot,format=raw,readonly=on,file=MeridianOS-x86_64.iso \
  -device ide-cd,bus=ide.0,drive=meridianboot,bootindex=1
```

双固件均退出码 0，光盘写字节 / 写操作 / flush 均为 0。关键串口段（两固件相同）：

```text
Files: RAMFS (lost on reboot).
TTY1 OS:/> version
Meridian OS dev (TTY ABI v1)
TTY1 OS:/> whoami
kernel-shell
TTY1 OS:/> hostname
meridian
TTY1 OS:/> shutdown
Shutting down...
```

原始帧仅保存为两张 PNG：[SeaBIOS](seabios.png)、[OVMF](ovmf.png)。**这是维护 Shell 启动回归。账户编解码仅由宿主夹具验证，客机未调用该入口；没有持久化、普通用户登录或服务启动验收，无路线图勾选。**

## SHA-256（全量日志只留摘要）

```text
112cf27d955b4b322664f76df2224be53f079fd957df879737113715b538096f  Live ISO
37ca66d369b239fa9ef105ed4031e0e4d770e50ddd373589d356348000daf8a6  host-gcc.log
1a1ae63eded30b70fa3e9c35726fe12bf49e36d9ab725edad893295bbbd6ae99  host-clang.log
2a3a798fe02c63262b34bd7f55ba11629988cc1264171aade1f411897448933a  seed.log
194cbffacb6cf547eb16b06e99fc29e37769fb419da06cb3be8a32bab9c5ba87  default.log
2a28a3e035529cd74c8bccac257bb8deaee16cfc02d685a98c5bcdf6231f6964  tight.log
05d10f5a724671d6f8ecaf31f12bb3021aa47d187dec3904a7972d43eee832a7  actual-compare-default.log
05d10f5a724671d6f8ecaf31f12bb3021aa47d187dec3904a7972d43eee832a7  actual-compare-tight.log
15a264f3aab6fd43749a3294f39b05cd90b06399c4c04dea45bd9b30bdcf7e81  account-preflight.log
7a48ecc58f80c0018f216801c9f10d91d647c7f48d02c03d6a2bc381ceff0bc3  account-guest.log
72ef9cf5d64326ae8a38d90335e3f858acf69d359c04b570a926a37b4e8d1188  live-evidence/bios/serial.log
1b8d41c3e8b76c5d9584d0f6df577af4afd309602bc1b16a5cee3cb591e26496  live-evidence/uefi/serial.log
cd623b7765e9fd762be2e87f2d2194847125aefdbd3a615a972849c81032474a  seabios.png
e4e04287ea04af74ea53fe3676290cf8c1e8ed2a3fa5550c5740daaa5aff4443  ovmf.png
```
