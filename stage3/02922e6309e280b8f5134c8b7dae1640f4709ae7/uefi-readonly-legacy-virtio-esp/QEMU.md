# OVMF 自动发现：单传统 Virtio 只读 ESP

2026-12-28 10:30–10:31（UTC+8），主仓 `02922e6309e280b8f5134c8b7dae1640f4709ae7` 的**默认维护** BOOTX64.EFI。只验证固件传输，不是安装系统。测试盘只有一个 GPT/FAT32 ESP，无数据、ROOT、HOME、部署封装或授权信息。生成和回读见 [HOST.md](HOST.md)。

隔离 x86-64 Linux 容器；QEMU 10.0.13，q35/TCG、1 vCPU、256 MiB、无网络。两个独立冷启动，每次从同一干净固件变量模板复制全新可写 VARS，OVMF CODE 只读；变量闪存不是数据盘。唯一数据盘是单链接 0444 的临时普通文件。未挂载其他虚拟盘或光盘，未设置 `bootindex`、未在固件界面手动选择、未注入键盘输入。设备为 `virtio-blk-pci,drive=meridianesp,disable-modern=on,disable-legacy=off,queue-size=128,vectors=0`，后端显式 `readonly=on`，不是快照写入。

**两次冷启均通过。** QMP 核对 TCG、数据盘后端实际 `ro=true`、唯一 `1af4:1001` 位于 `00:02.0`。固件自动载入并启动的条目均为 `UEFI Misc Device`，设备路径与该 PCI 位置一致；串口随后到达维护 TTY，报告 RAMFS。夹具前、中、后 SHA-256 不变。只说明本次 OVMF/QEMU 组合在此装接方式可自动发现该 ESP，不据此断言真实硬件的默认发现行为或已安装系统的只读卷发布。

```text
cold1 fresh vars 5d2ac383371b408398accee7ec27c8c09ea5b74a0de0ceea6513388b15be5d1e
cold1 QMP: TCG, sole disk ro=true, legacy PCI 1af4:1001 00:02.0 PciRoot(0x0)/Pci(0x2,0x0)
cold1 PASS: BdsDxe: starting Boot0001 "UEFI Misc Device" from PciRoot(0x0)/Pci(0x2,0x0)
cold2 fresh vars 5d2ac383371b408398accee7ec27c8c09ea5b74a0de0ceea6513388b15be5d1e
cold2 QMP: TCG, sole disk ro=true, legacy PCI 1af4:1001 00:02.0 PciRoot(0x0)/Pci(0x2,0x0)
cold2 PASS: BdsDxe: starting Boot0001 "UEFI Misc Device" from PciRoot(0x0)/Pci(0x2,0x0)
```

首次准备脚本的匹配表达式转义错误，解释执行前退出（无虚拟机）。一次初步实跑中两个来宾实际上已到维护台，但宿主断言误要求固件标签包含 “Virtio”，两轮都未通过该断言；修正为核对 QMP 得到的 PCI 位置与固件路径，不改固件、设备或夹具，并用全新变量各重跑。失败的完整日志只留 SHA-256。

复现：严格按 [HOST.md](HOST.md) 生成唯一 ESP 夹具；将该源码构建冻结的 `scripts/qemu.py` 所在目录加到 `PYTHONPATH`（主仓固定工具版本 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`），匹配的 OVMF CODE/VARS 绝对路径分别给 `OVMF_CODE`、`OVMF_VARS`，用 PATH 中相同版本的 QEMU，随后在临时记录目录运行 `python3 -B <boot-esp.py 路径> <临时 ESP 磁盘绝对路径>`。运行驱动用于受控测试，不加入产品。

实际截图（仅维护 TTY）：[第一次](cold1.png)、[第二次](cold2.png)。未验 SeaBIOS、预制正式部署盘、真实根切换、HOME、init、登录、正式用户态 Shell 或持久保存；无路线图勾选。

全量记录与测试驱动仅留 SHA-256：

```text
7d67a8a286cde78c44a4f7731baca25f1c880e2e09afd0965ecea58717171920  boot-esp.py
248647d8068d89011f4c67359f29143a46f0a7af0aa8319642bc34a55bd55f2a  transport.log
74a6a79866cf078e24674f8386a6d0725999ee21bb9d4ec61b6c250c0864b958  invocation-syntax-failure.log
f3f8d896435dd386634bc240bc621e6f9aaadc463fe005315566e153d4e46692  pilot/boot-esp.py
b542dfdda218383af906abcc09dd57960d7b8e74da178b26d390f118b0ffe0c9  pilot/transport.log
177651da97502edd1ae1293acde21ea5f79fed28b9914b765d3d7cbfda0b7820  cold1-firmware.log
6366dae7387f88010a3b0d84b03af7f998ea5c20c4241d43eed1035a5e38159e  cold1-serial.log
05754e7aeea5564e02e6299da4ee70a7be64bbf9da8007151279198497db2992  cold1-qmp.log
48e11b05d03436899538266eca706019e7f68043c31bc21b774d0ab810537863  cold1-stderr.log
177651da97502edd1ae1293acde21ea5f79fed28b9914b765d3d7cbfda0b7820  cold2-firmware.log
6366dae7387f88010a3b0d84b03af7f998ea5c20c4241d43eed1035a5e38159e  cold2-serial.log
cfdd10fe2ea77aeb036bc0d0a11a7266fe5805f73af1e357d058831f73ded0ea  cold2-qmp.log
48e11b05d03436899538266eca706019e7f68043c31bc21b774d0ab810537863  cold2-stderr.log
177651da97502edd1ae1293acde21ea5f79fed28b9914b765d3d7cbfda0b7820  pilot/cold1-firmware.log
6366dae7387f88010a3b0d84b03af7f998ea5c20c4241d43eed1035a5e38159e  pilot/cold1-serial.log
a199182b28e3572a230fb5bff311e5c4fdf2eeedc7ae70a9c0217a51aad20397  pilot/cold1-qmp.log
f9a0bd6d5e1d808b008398c3908f7520738cd303199c37449c2a026b41129015  pilot/cold1-stderr.log
177651da97502edd1ae1293acde21ea5f79fed28b9914b765d3d7cbfda0b7820  pilot/cold2-firmware.log
6366dae7387f88010a3b0d84b03af7f998ea5c20c4241d43eed1035a5e38159e  pilot/cold2-serial.log
9b77a96a446b603adedc2fa1a8e3c8591fa9994adef4c04de03c06d50c4225da  pilot/cold2-qmp.log
f9a0bd6d5e1d808b008398c3908f7520738cd303199c37449c2a026b41129015  pilot/cold2-stderr.log
059917169923ce76d00a0ba7a35ef3a3f052268c12a6a66955288539347a25db  curated/cold1.png
059917169923ce76d00a0ba7a35ef3a3f052268c12a6a66955288539347a25db  curated/cold2.png
```
