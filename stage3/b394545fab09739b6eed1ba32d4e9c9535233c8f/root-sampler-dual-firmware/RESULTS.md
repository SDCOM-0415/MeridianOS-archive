# 根卷首读排查：双固件精确采样路径对照
- 2027-01-01 14:58–14:59（UTC+8），主仓 `b394545fab09739b6eed1ba32d4e9c9535233c8f`，源码树 `a025ad6c2f1bfa74ee04b15ea6beaabfc64fc7c6`。不修改主仓，不生成 ISO/CI/标签/Release。
- 结果：两种固件、两种布局，四次冷启动均跑通两次真实 Virtio 只读采样。两个额外负例按预期拒绝。零写入、零 flush。**这是隔离内核诊断，不是实际 mountd 首 READ、READY 或登录验收。**

| 固件 | 合成布局 | 连续两次内核 PIT 拍数 | 采样内 Virtio 读通知 | 全启动数据盘读请求 |
| --- | --- | --- | --- | --- |
| SeaBIOS | A，ROOT 内 HOME | 5 + 6 = 11 | 95 + 95 | 815 |
| SeaBIOS | B，同盘独立 HOME | 7 + 7 = 14 | 170 + 170 | 1250 |
| OVMF | A | 9 + 4 = 13 | 95 + 95 | 815 |
| OVMF | B | 6 + 7 = 13 | 170 + 170 | 1250 |

PIT 每拍约 10 ms。单次采样 4–9 拍，两次 11–14 拍，为探针包住的实际采样时间（含读盘、校验和控制器复核），不是纯设备延迟；全启动计数另含准备和程序配对。两次之间只读取 PIT 与计数器，不打印。本次隔离环境下两次实际采样未耗尽正常 100 拍预算；不能外推正式服务调度负载，不能认定历史超时根因或已修复。

## 试验边界
- 使用原 `Mounted::check_storage` → `Mounted::sample`、原 GPT 扫描、封存复核、Virtio 提交/完成，构建仍启用部署用 GPT CRC 查表和原连续读取。只在一次性只读诊断件的 NOTIFY 后计数，不改传输决定。私有 `Mounted` 不发布到全局视图；确认五个同版 ELF 只作数据、不执行。诊断件未链接生产授权、服务发布或登录入口，无 Shell、无部署 PE 槽。合成夹具不含账户，不接受真实系统盘，不调用正式制盘或审批。
- 负例：SeaBIOS 的 A 诊断件挂 B 夹具，夹具分区数不符，`ROOTQA: FAIL stage=12`，5 笔读；OVMF 的 A 诊断件挂 A 的独立副本，先只在宿主将末扇区 GPT 备头清零，`ROOTQA: FAIL stage=11`，3 笔读。两轮都停止在采样前，没有任何服务发布。破坏版盘 SHA-256 `29b515b3bea4bc3edb05d1e15040fb3e9c50569886681a90c9233d2ce01d6dd8`。
- 剩余验收：同版独立核准介质和受信部署方式就绪后，分别验证实际 init 发布、mountd 原期限内完成 184 B 首 READ、监督者确实收到 READY 和登录提示；新旧构建不能混作同轮时序。

## 复现概要与真机范围
1. Linux x86-64 云机，LLVM/Clang 19.1.7、NASM、Rust 1.85.1（另有裸机 x86_64-unknown-none sysroot）、QEMU 10.0.13 q35 TCG，1 vCPU，256 MiB，无 KVM/网卡。工具按主仓 pin `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 校验。用[已归档的宿主夹具说明](../root-first-read-file-backed/RESULTS.md)构建同一五 ELF、生成 A/B 只读普通文件。A SHA-256 `7dc0dcda9b279afe3dbc175c02d73faab533a38abbc54d6f34256ad05c303a28`，B `637f1371b624fb9dcc9effa3de8c1afae02ab405de0ea41d70da0b4b55949d52`。
2. 保持一次性目录结构：干净检出放 `repo/`，夹具在 `data/`，本批测试源码放 `qa/`。在 `repo/` 按上一记录用裸机 sysroot 编译 ELF，然后用默认 UEFI 目标 sysroot 执行 `python3 ../qa/prepare.py`、`make -f Makefile -f ../qa/probe.mk VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 -j4 rootqa`。核验最终链接映射无发布、授权、原生服务或登录入口。EFI 各 386048 B，A SHA-256 `f15c74caa91d93ea8686d3fec0c71ee1f65bf3e2fa7a738a929346400298a878`，B `08ffd1e345d4d4b01d1ca5eda6f650b48997ba3b4f1310db3286c08448281cc7`；BIOS 各 1048576 B，A `65af83a827bddf8d3504e3036b69b841a44c2c78d49597ac751acdfe6c301744`，B `cc0632c3a181d4fde7ba7a63899f65ce5f5d64cfa559a490c97316453c12e8c1`。
3. BIOS 复制再补零至 128 MiB；UEFI 在 64 MiB 私有 raw 格式化 FAT32，复制到 `/EFI/BOOT/BOOTX64.EFI`，读回 cmp。启动器 `qemu-system-x86_64 -machine q35,accel=tcg -smp 1 -m 256M -nic none -boot strict=on -drive if=none,id=bootusb,format=raw,readonly=on,file=BOOT -device qemu-xhci,id=xhci -device usb-storage,bus=xhci.0,drive=bootusb,removable=on,bootindex=1 -drive if=none,id=sample,format=raw,readonly=on,file=SAMPLE -device virtio-blk-pci,drive=sample,disable-modern=on,disable-legacy=off,queue-size=128,vectors=0`；UEFI 用只读 CODE、各自 VARS pflash。串口保留 `ROOTQA: HALT no publication no services`，QMP 核对 TCG、双盘只读、样本写/flush 为零、四组 PNG，运行前后比较两盘 SHA-256。
4. 截图：[SeaBIOS A](bios-A.png)、[SeaBIOS B](bios-B.png)、[OVMF A](uefi-A.png)、[OVMF B](uefi-B.png)。没有真机、VMware、部署安全模式、普通用户服务、登录或 HOME 持久化验收。

归档版 `qa/prepare.py` 已去掉原脚本对 `observe.c` 的重复追加（归档的 C 文件已包括该原 SHA 例程），SHA-256 `3e920fd58603c73ba7d5c1e1b36f392e62fa5634d58273c13a6a30da9892c2fa`。下列保留原执行脚本摘要。

## 全量日志与源码 SHA-256
```text
ce8bdd065a88b9fae842c8890054ccc0c9abe251717e50d3d824ce6b08712b41  bios-A/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-A/kernel.log
2f9d3641089d3ff8cf01f57bb4d85c4d669fab5ef6d7c4adde464c8c1147371f  bios-A/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-A/stderr.log
72f15eb32ec8c15274c4ac6c0aea682fabc2b7929a460a8d60c0e04be05c6046  bios-A/screen.png
7873884ae622dcc435efefa343f5951bc31e2029929d718d476ebc87dd7f3cd4  bios-B/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-B/kernel.log
718e13c143d0d101faddaff61e238c9757e30d7f8f5a4171ca772a5b6552755b  bios-B/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-B/stderr.log
c20cbe9975d589eefcde2edff35d520ea476c4d05ec192d37804ff8952c75972  bios-B/screen.png
269020f527afe733a79f1783c734ee9dd50e82e5625c16503fbfed4b132fa763  uefi-A/serial.log
680ee9884ed79ac8e0c77745e915b909ce5756abc6360adae52fe26aa415beac  uefi-A/kernel.log
10e4adc8297a04dd9d581ff3c24d338394b61f22539cfb3cc5a8d1eeba50f380  uefi-A/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-A/stderr.log
1f45f9e18d3641a059c097832bd0b9b2e9574533fda79fb8e737347461905546  uefi-A/screen.png
fbd7780c1a88bf6176265a73ce374e8e1be6fe845eb6b165670b24a1a9682c18  uefi-B/serial.log
680ee9884ed79ac8e0c77745e915b909ce5756abc6360adae52fe26aa415beac  uefi-B/kernel.log
9d0de61d9ded72b60e889fbf8cb1fcc715f20534bf0e3c31a24275fe884817b8  uefi-B/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-B/stderr.log
8c58c31d09372496e8674d778abd25620c3afd331055200216986b0778f4243c  uefi-B/screen.png
e6e9176d3c445500229bb39b87764d3a3d9450f2976cfd447427ea8381928930  qa/fixture.py
62d170f898a0cc59c9ba22a650d21b332a1a886dac0694a3e930979852c32b18  qa/observe.c
7196e9cc906d90ec9426509bc49b7180e6b42eabda09d21db37009169a4362ea  qa/observe.rs
9f8b1595bcf2af0cd6fb006d8927665a94c63100722e5696a54416b38d50e15f  qa/prepare.py
63aec696527df9ca2757a9406ad42defab0922fc4c10f5b34bd9eea67595776b  qa/probe.mk
eb4455467b13ad415a0c6c998b374a55c5ce2b5ceaa997e23019d72cad73838e  logs/fixture.log
8cce0c3358d2bd06215cbae200f63bb394e07757d34ce0518d2a4daf1eedd94c  logs/native.log
0c1cfc30bc0e89e8ab751c6b7759e4a77f86018bea0423df67a65edd118a9ab2  logs/probe.log
9ec78d5b5f35f75b731ebe3b2df2c0c0f13fc78538c6337a3ca893d3ebf0114d  logs/tool.log
c82db43168b27766fa7b5e5c5b5dfec7c647c59d6dd59019ce5ee959d4525719  bios-cross-layout/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-cross-layout/kernel.log
4a400dae693fd293a0f17e297fe88acbd0d0b4dc286bf386bc3b03699a0837d0  bios-cross-layout/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-cross-layout/stderr.log
ca56d56e21cfda7188573e460431d3f39710d3ba9fac957dccfb508e709b31ba  uefi-bad-backup/serial.log
680ee9884ed79ac8e0c77745e915b909ce5756abc6360adae52fe26aa415beac  uefi-bad-backup/kernel.log
ccef26ef576c312efbde1f370fd9bec96da2a359ea6dc541967b1dea1fd2eab3  uefi-bad-backup/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-bad-backup/stderr.log
```
