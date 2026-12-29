# VMware PCI/ECAM 发布前的宿主与 QEMU 证据

2026-12-29（UTC+8），主仓 `2f1fc2f988c0cb77b5f9bc6e8341209abcbf2170`，完整树 `7d01a559c763aa35583b08bd9b9de05ac879c21a`。Dot Linux x86-64 容器，Clang/LLD 19.1.7、Rust 1.85.1、NASM、QEMU 10.0.13。预告独占时段 10:55–11:08，实际全部进程于约 10:57 前退出；实际 QMP 核对 TCG，无网络或真实磁盘。不算 VMware、真机、已安装 ROOT 服务或阶段 3A 验收。

`make VERSION=dev all check`、`make VERSION=dev iso usb`、`make VERSION=dev smoke` 通过。Live PE 1,024,512 B，磁盘启动链 1,031,680 B 限额内余 7,168 B；ISO 20,273,152 B，USB 67,108,864 B。双启动 SeaBIOS/VBE 和 OVMF/GOP 的默认 smoke，准确检验重启、PIT、Virtio 临时盘写回恢复、TTY 与异常退出。

额外在同版只读 ISO 上用 `check-guest.py` 测 SeaBIOS 和 OVMF × 桥接（两个 QEMU 根端口）/精简（无根端口）。四组均识别两个 AHCI SATA 临时文件盘（128 MiB，每组独立）。在 `pci ext` 中逐项核对已接纳的预期 QEMU 根端口。已知非空保护盘仅最后一字节非零，真实磁盘菜单拒绝建表，QMP 报告该文件盘写入 0 B，关机后整盘 SHA256 不变；真正空盘创建 62 MiB MBR 分区，结束原进程后再起一台新 VM（新 UEFI 变量副本），读取到原分区，并确认冷启期间两盘 SHA256 不变。四 PNG 为首次窗口拒绝改写的实际界面。精简 QEMU 是对照拓扑，不模拟 VMware 的 CPUID/七项精确 PCI；后者用独立合成宿主夹具验证，并留用户上机复测。

两次初始失败皆为测试驱动配置：将 QEMU 执行器放在同名 Make 变量的环境，导致 smoke 误把脚本命令当执行器而未启动；另一次真实 BIOS 试验中 QMP 拒绝键码空格字符串。分别改用 PATH wrapper、合法键码 spc 并在同一窗口复跑全套，无需调整目标系统、截止或保护。保留失败原始日志摘要。GitHub Actions 开发 ISO 与其 SHA256 不在本地证据内，需对同提交的 workflow_dispatch 产物另行核验。

## 关键输出

~~~text
PASS: UEFI/cold boot/reset, 1280x800 GOP console, page/heap checks, PCI, PS/2 key input, PIT interrupts, thread scheduling, virtio read/write/restore, TTY directory isolation and exact screen restoration, serial I/O, echo, Ctrl+C, raw, isolated #UD panic
PASS: BIOS/cold boot/reset, 1024x768 VBE console, page/heap checks, PCI, PS/2 key input, PIT interrupts, thread scheduling, virtio read/write/restore, TTY directory isolation and exact screen restoration, serial I/O, echo, Ctrl+C, raw, isolated #UD panic
bios standard live PASS roots=2 AHCI=2 guard_writes=0
bios standard cold PASS roots=2 AHCI=2 guard_writes=0
bios minimal live PASS roots=0 AHCI=2 guard_writes=0
bios minimal cold PASS roots=0 AHCI=2 guard_writes=0
uefi standard live PASS roots=2 AHCI=2 guard_writes=0
uefi standard cold PASS roots=2 AHCI=2 guard_writes=0
uefi minimal live PASS roots=0 AHCI=2 guard_writes=0
uefi minimal cold PASS roots=0 AHCI=2 guard_writes=0
AHCI: cannot verify empty disk
> sd0p1 - 62 MiB - 0xda - Unformatted
AHCI: cannot verify empty disk
> sd0p1 - 62 MiB - 0xda - Unformatted
AHCI: cannot verify empty disk
> sd0p1 - 62 MiB - 0xda - Unformatted
AHCI: cannot verify empty disk
> sd0p1 - 62 MiB - 0xda - Unformatted
~~~

## 原日志和本地介质 SHA-256（只留摘要）

~~~text
f75f4d4e402ed1771954a3210a054ba8ac5decc316c17a5357560865d104d2c1  baseline-all-check.log
1c34c21499b65c8a2d7bbc3f4375e66ed8876eb70568dd621c2deb77574a4d2b  final-all-check.log
50c994c8e09f96411c76f718af2b3cf653de63d6df471eeb1da728db270b09ca  final-iso-usb.log
224346f6620ce36df46bd20bc056922567fc955e70f71d5d06e0811389d2a5c6  initial-smoke-failed.log
671d091cc5a5df5d344453bab993575a7e7346227ba7c6174835a73663b717cb  initial-guests-failed.log
ede0a183db6aba672c7a005cb1b96609d5a4e656dcf1e99fe13f41e5fadd6ded  final-smoke.log
02b1bdb55ac307e6f6219b2da6545da63a2dcef1e409d2a36dc6c52260c902da  final-guests.log
56bf4419340e3fd1fd5133d8debc57c3cb2340750eaf625b8d4aea77cb272e7b  profile-host.log
42e7eb4bf9765207f67cfc09df60f043e8897ad18b7b0a722dae78db5ff0879d  pcie-host.log
642f2248470449458854993eef6da7c7da99ce14eb2f43027b76d47fcfd948a6  src/build/MeridianOS-x86_64.iso
bc124eb6cc0d4375a007ec15bf110a1527a85afdbbd27a6ed36ab3043a8f03a5  src/build/MeridianOS-x86_64-usb.img
7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81  guest/bios-minimal-cold/kernel.log
d09b2ce5f1cd2a2d10e1ecca5ba4068fb86320e6a4c45292ddc995dc9ad9caab  guest/bios-minimal-cold/serial.log
6dffab8f4f429a89435731686e79a21387fb64b09d9f3698765f5245c326250c  guest/bios-minimal-live/kernel.log
860157739b82bd3b041cf1f74f2b73a92ba648bd5dd607d28b67bbcd7a378578  guest/bios-minimal-live/serial.log
7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81  guest/bios-standard-cold/kernel.log
c622a22d9fad1bf2f74065500bc643a8fe54ebee75bfbab668c477613f093314  guest/bios-standard-cold/serial.log
6dffab8f4f429a89435731686e79a21387fb64b09d9f3698765f5245c326250c  guest/bios-standard-live/kernel.log
8bf65ebacf2bb0b83a6068bded22556349e43bcdf86ebf18fe55bd67dbb1daf7  guest/bios-standard-live/serial.log
f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb  guest/uefi-minimal-cold/kernel.log
7a202b908467dcd5956aa5297219f6f0017c83dfbb11001a4a7815c00b2f5e56  guest/uefi-minimal-cold/serial.log
49d127fdf27ea25c162d6f32b12622951651e53cfbf014dc708edf4863924384  guest/uefi-minimal-live/kernel.log
98b922284a0346d06d61c717cc515d019ffc24c63ac93c003c5a11140926e141  guest/uefi-minimal-live/serial.log
f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb  guest/uefi-standard-cold/kernel.log
9eda76e6bd744e153d843ca74f2c4e31038b1bcc307ba81e2f9b6afb33338493  guest/uefi-standard-cold/serial.log
49d127fdf27ea25c162d6f32b12622951651e53cfbf014dc708edf4863924384  guest/uefi-standard-live/kernel.log
ba4a141a7a85b0576138a0e910ba40f8caf33a84743af0b3ba2ff0b68947e485  guest/uefi-standard-live/serial.log
~~~
