# 裁剪 Live 的只读 ext4 资料目录诊断：双固件

2026-12-25 UTC。主仓 `578ea4973f620b15060897bf89793b70e5d8d4c7`、树 `f775a51949ff773052de1ca913fa96d71e54c13a`。独立 x86-64 云端容器，QEMU Q35 TCG、单核、256 MiB，无网络。单独构建 `EXT4_DIR_DIAG=1 SHELL_RAMFS=0 SHELL_FAT32=0`；工具固定为 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，UID/GID 1000、umask 0077，`LC_ALL=C TZ=UTC nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb` 完整通过。该版 Live PE 783,872 B，未修改 BIOS 上限。构建矩阵和宿主结论见 [host.md](host.md)。

## 首次超时与复跑

首次 SeaBIOS 在第一条命令前已进 TTY，测试脚本误等 `TTY1 OS:/> `，两个文件后端关闭时实际提示为 `TTY1 OS:?> `；等待超时，未执行诊断，停止后未启动 OVMF。合成盘副本摘要未变。保留该次状态与摘要，改脚本提示匹配，不改 ISO 或夹具，重新告知后再开独占窗口。

## 原样客机

05:12:44–05:12:59 UTC 各一台 SeaBIOS、OVMF。唯一启动介质是原 Live ISO（只读），另接已批准的 128 MiB 合成资料盘的一次性副本（原文件 0444，QEMU 使用 snapshot 临时层），不是系统盘或 HOME 实例；OVMF 变量有独立临时副本。

- `version` 正常，`ls` 明确不可用。用合成盘的 PARTUUID 与 FSUUID，`disk ext4-dir … /home` 列出一项 `file leaf`；`disk ext4-dir -d … /home` 只回报目录自身 `inode=17 generation=287454020 uid=0 gid=0 mode=0755`。两种读取都有合成盘读计数增量。
- 嵌套参数 `/home/leaf` 报用法，没有新增盘读取。最后经 ACPI S5、UEFI ResetSystem，两个退出码均为 0。ISO 和合成盘都没有写入或 flush，源夹具和一次性基底的摘要前后相同。
- 实际关键画面：[SeaBIOS](bios.png)、[OVMF](uefi.png)，无 PPM、镜像、缓存或全量日志入仓。仅只读普通资料诊断，不验证挂载、真实根卷、系统服务、正常账户 HOME 或用户程序。

## 摘要

```text
9d8dd80bc0d4a5d420162652cdc5f93f26e2c57eee3bb77c8cf4b7125b2a8cfb  synthetic-data-fixture
8f94554e546746dcc420e892b24f0d1945cfc39b05b8aef9069ea587c03c5420  dir00-live-iso
9cf1e76edfc47a8311de6bcf3de971d7cbcd78f0cd89def5d8012d8f5b03f4a2  dir00-build.log
37b8e34a8c48f1a18d27fda7f486f64886c17508687be359878c20ca0074df31  dir00-guest.log
04fcdc3ec4567aaec9d5c3abd31b7ba650b4199a41a45f6dcf3b0b69c71f26b9  dir00-guest-retry.log
3c87db9225a4096014bd24e9a7b896366e9c3c03b7155c3946fe1db3c5a19ab2  old-bios-serial.log
e625d04c5ba654700f2234eb144edbb52c579a7101514f709bed7214a250b227  bios-serial.log
8461bda353f4ffacd5504e0c9da42336e80c8b829c0447282d9a727e737412ed  bios-kernel.log
368154c5b36490cc4bc1a51a5175a9074f0f2826ba1fffb92a6596f1cff2aaf2  bios-qmp.log
714adeb9e40ade11f9330a9f7e7b5cdd698a72199223750e2f0f6f07e9e88bef  bios-screen.png
34843f1273cca9ac71cdb7da2f084271a02261fe170e9d1e4ad2e2407385742d  uefi-serial.log
38708d37a007f124a0c0528bde5ea12a956d9d7fccf506d4a273071afd178317  uefi-kernel.log
a0630fe45d0e9f6314f75e260866bac525e7bea921170dd7a454ff3028e82b69  uefi-qmp.log
1b94cf1b4b9561653a8e83086165c928b7eea9148a0aec68f1c93621df2e2069  uefi-screen.png
```
