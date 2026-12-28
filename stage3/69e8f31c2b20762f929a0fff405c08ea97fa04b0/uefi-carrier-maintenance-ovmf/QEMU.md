# 布局 A 整盘写入器：OVMF 自动发现维护 EFI

2026-12-28，主仓 `69e8f31c2b20762f929a0fff405c08ea97fa04b0`（树 `00bfa30453b9e29af7e0d89522df5897497bbf02`）。这是同一写盘器的**固件传输复核**，不是正式交付或已安装启动。

- 宿主在非特权、隔离的测试副本内使用该提交默认构建的公开维护 `BOOTX64.EFI`（无 `.mrdroot`）作为惰性镜像输入，另创建只含普通示例文本及空目录的 ext4 ROOT。调用原同源制备和读回函数生成一份 128 MiB 普通文件；不调用正式严格接收 CLI、不准备批准材料或已封装 PE。mtools 从实际 ESP 原样读回维护 EFI。QEMU 输入是该已复核字节的独立普通文件，启动前后摘要相同。
- QEMU 10.0.13，q35、TCG（QMP 确认非 KVM），1 vCPU、256 MiB、无网络、没有 CD、无其他数据盘。两次 OVMF 冷启动使用分别从同一干净模板复制的新 VARS，没有 bootindex、菜单操作或按键。QMP 验证唯一数据盘为只读传统 Virtio（PCI 1af4:1001 00:02.0）；固件日志按相同 PCI 路径启动，来宾 UART 确认完成 ExitBootServices 并到达维护 RAMFS 提示符。
- 两次均通过。真实 QMP GOP 截图：[冷启动 1](cold1.png)、[冷启动 2](cold2.png)。两帧像素可以相同，来自独立启动。没有存档原始 PPM、实际镜像或全日志。
- **未验：** 实际独立核准的部署交付链，正式 ROOT 切换、服务启动、普通会话、HOME 持久化或 Legacy。维护入口保留 RAMFS，此时不是从 ext4 执行。3A 不新增勾选。

关键日志（两次均观察到）：

```text
QMP: TCG, sole disk ro=true, legacy PCI 1af4:1001 00:02.0
BdsDxe: starting Boot0001 "UEFI Misc Device" from PciRoot(0x0)/Pci(0x2,0x0)
UEFI: ExitBootServices complete
Files: RAMFS (lost on reboot).
TTY1 OS:/>
```

同仓的宿主脚本按项目固定 qemu.py，给它本次独立生成的测试普通文件及预先核对的 SHA-256，设置匹配 OVMF CODE 和 VARS 路径。不得给它真实设备或交付件。实际复核将本次 SHA 固定在脚本，归档副本以第二参数传入。开发测试中对当前默认 EFI 使用同源制备函数的方式在宿主报告已有构建/测试上下文；本报告不包快照、磁盘或程序。

```sh
python3 boot-carrier.py "$test_raw" "$expected_sha256"
```

## SHA-256

- 维护 EFI：`fab82cdd8fb9b5bfd4ed5a0681b5f3aa0b9ddc9cdb3d74cbd84b737ed968d07c`
- 测试整盘（进出两次启动不变）：`f9962038b870e97d8774adae14b5bbebaa6f679ff5107c435ddac69d9f1bfa85`
- 干净 OVMF VARS 模板：`5d2ac383371b408398accee7ec27c8c09ea5b74a0de0ceea6513388b15be5d1e`

完整日志仅留摘要：

```text
a1bcd5b5ce5d4eff09eb3e8513e28967044ebb83d62cddc1be8374e60fc6a4e4  prepare.log
8d2336584492837f004ea03371068bcfb91b9bf504dc55e592925279078a3a1a  maintenance-pe.log
248647d8068d89011f4c67359f29143a46f0a7af0aa8319642bc34a55bd55f2a  run.log
31c69b0ec6c81ae965a747cd2d9d8f79a25e47694d16232c5d75f09ffe0f4d88  cold1-serial.log
177651da97502edd1ae1293acde21ea5f79fed28b9914b765d3d7cbfda0b7820  cold1-firmware.log
7fb28061223fb577262eee666da0ada824c3a8d1cbfb7105b423f4cd55666bf1  cold1-qmp.log
af2ad580ca839da8f7ffbf725bd7a3139b3c2863494a982ca8a57f68ed4b17f2  cold1-stderr.log
31c69b0ec6c81ae965a747cd2d9d8f79a25e47694d16232c5d75f09ffe0f4d88  cold2-serial.log
177651da97502edd1ae1293acde21ea5f79fed28b9914b765d3d7cbfda0b7820  cold2-firmware.log
ebbd943dda63721526f15bd1f9cf2353b202c1ccfdb620c1c849765416c07692  cold2-qmp.log
af2ad580ca839da8f7ffbf725bd7a3139b3c2863494a982ca8a57f68ed4b17f2  cold2-stderr.log
c441078cb270294222293f182fcd7f5bcb8dec74cc565a12e95a075c8232c2ca  cold1.png
1167003539bcb94567de81d77ed61f27e0d77e2d309947521ea20f32c6912e7a  cold2.png
```
