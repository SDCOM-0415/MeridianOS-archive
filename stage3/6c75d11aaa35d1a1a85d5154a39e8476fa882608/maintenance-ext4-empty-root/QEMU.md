# 维护版只读 ext4 空根查询：SeaBIOS / OVMF

2026-12-28，正式发布提交 `6c75d11aaa35d1a1a85d5154a39e8476fa882608`，实测树 `ec5c525dd2a0616bbc0e488693e82dec1bf6daaa`。负对照为 `a4fe3b6b81129ea9bfe21294385f227b732d5690` 默认维护 EFI，效果亦见先前[同一合成布局 B 的真实来宾记录](https://github.com/SDCOM-0415/MeridianOS-archive/tree/fe02e4ebb7c3461d24ac952ae8d6df6210a73e4d/stage3/ab71a8bf175e3ee402960b7749854b0ace9d9b87/layout-b-maintenance-ovmf)。本次不从 B 盘上的旧引导文件启动，把它只作数据盘附接。既不选择安装根卷，也不启动已安装服务。

- Linux 隔离容器、QEMU 10.0.13 TCG（QMP 确认 KVM 未启用），q35、1 CPU、256 MiB、无网络。根代理在独占时段操作。专用维护 EFI 或 BIOS 引导使用各自私有临时副本，启动索引只给该设备；候选目的与对照均附接同一个普通 192 MiB 合成只读文件。QMP 查验数据盘只读及全部设备组合。分区为惰性 ESP、ROOT、空 HOME；无账户、凭据、持久部署记录、访问授权。
- 要求独立维护启动后才用 QMP 键盘下发命令，盘内真实三项 PARTUUID 一致。诊断 UI 显示两个设备（另一个独立维护引导盘无 GPT），但恰好三条来自合成数据盘的 GPT 分区。最初测试脚本误预期只有一个被枚举的磁盘，负对照启动后在首条计数断言停下；核实 QMP 和独立启动盘后更正为两设备、另盘无 GPT、三分区不变。该轮未完成负对照，日志 SHA 仍保留。下一轮对照和候选 OVMF 达到预期，SeaBIOS 从 1 MiB 私有启动镜像进入维护版后，AHCI 启动盘未达到 128 MiB 的普通容量门槛，盘清单拒绝，未到 HOME 实测。最终以同样启动负载为前缀，仅向另一个私有启动副本补零至 128 MiB，不重写原镜像或数据盘，再做双固件复跑。首版还发现独立配对构建内部类型重名，终版仅改名称并已重建；两版默认 EFI 与 BIOS 产物哈希一致，最终来宾仍另跑，不沿用前两轮。
- 对照的空 HOME 仍显示 `ext4: invalid metadata.`；候选的 SeaBIOS、OVMF 均报告该卷正确 UUID、4 KiB 块与根 inode 2 的 0:0/0755。三次真实来宾的非空 ROOT 元数据均一致；将 HOME FS UUID 当 PARTUUID 查找一律拒绝。屏幕和串口仅证明维护报告，不作为部署根选择、HOME 挂载、权限或写入证据。
- 合成数据盘三个有效运行前后全量 SHA-256 均为 `172e18c590bfd7a8c5d261d844d45ab24cd5c986662c1764ecd4532e8b2ca082`。EFI 启动件或 BIOS 私有引导盘也按脚本核对无变化。没有附接任何实际系统盘。

复跑：按照同一档位构建维护版，使用 Makefile 固定且逐文件验证的工具提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，选择 QEMU 及匹配的 OVMF CODE/VARS。在独立输出目录运行：

```sh
PYTHONPATH="$CANDIDATE_BUILD/meridian-tools/f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da/scripts" \
  python3 -B "$EVIDENCE/root-meta-scoped.py" "$BASE_BUILD" "$CANDIDATE_BUILD" "$SYNTHETIC_DISK"
```

路线上未新增勾选。

## 定向测试及截图

- [原版 OVMF 的空 HOME 误报](baseline-uefi.png)
- [候选 OVMF 的空 HOME 只读结果](candidate-uefi.png)
- [候选 SeaBIOS 的空 HOME 只读结果](candidate-bios.png)

```text
baseline-uefi: disk ext4 dee5084f-82f7-4e6c-89cb-e9448b14526f
ext4: read-only UUID=619dcce2-330a-4110-9d98-7f342c00d731 blocks=16384 bs=4096
root inode=2 uid=0 gid=0 mode=0755
GPT: PARTUUID not found.
baseline-uefi: disk ext4 93c5b324-9713-4940-a952-90a31e2b1122
ext4: invalid metadata.
baseline-uefi: PASS, explicit uefi maintenance boot and unchanged read-only fixture
candidate-uefi: disk ext4 dee5084f-82f7-4e6c-89cb-e9448b14526f
ext4: read-only UUID=619dcce2-330a-4110-9d98-7f342c00d731 blocks=16384 bs=4096
root inode=2 uid=0 gid=0 mode=0755
GPT: PARTUUID not found.
candidate-uefi: disk ext4 93c5b324-9713-4940-a952-90a31e2b1122
ext4: read-only UUID=c261420d-d4b4-479f-91a2-5b1aa0e65029 blocks=16384 bs=4096
root inode=2 uid=0 gid=0 mode=0755
candidate-uefi: PASS, explicit uefi maintenance boot and unchanged read-only fixture
candidate-bios: disk ext4 dee5084f-82f7-4e6c-89cb-e9448b14526f
ext4: read-only UUID=619dcce2-330a-4110-9d98-7f342c00d731 blocks=16384 bs=4096
root inode=2 uid=0 gid=0 mode=0755
GPT: PARTUUID not found.
candidate-bios: disk ext4 93c5b324-9713-4940-a952-90a31e2b1122
ext4: read-only UUID=c261420d-d4b4-479f-91a2-5b1aa0e65029 blocks=16384 bs=4096
root inode=2 uid=0 gid=0 mode=0755
candidate-bios: PASS, explicit bios maintenance boot and unchanged read-only fixture
```

## 默认维护回归

同一终版和临时环境以 `make -j1 -k REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798416000 smoke` 运行项目双固件回归。SeaBIOS 和 OVMF 各通过冷启动与复位，包含内存、PIT、PS/2、串口、TTY 隔离、Ctrl+C 和项目自带隔离 Virtio 测试盘的读写还原。该 smoke **未附接布局 B 数据盘**。第一条 smoke 调用把 QEMU 启动器设为同名环境变量，Makefile 展开覆盖了它，宿主两次未能启动虚拟机；清除该变量并把验证过的启动器放入 PATH 后通过。

```text
PASS: UEFI/cold boot/reset, 1280x800 GOP console, page/heap checks, PCI, PS/2 key input, PIT interrupts, thread scheduling, virtio read/write/restore, TTY directory isolation and exact screen restoration, serial I/O, echo, Ctrl+C, raw, isolated #UD panic
PASS: BIOS/cold boot/reset, 1024x768 VBE console, page/heap checks, PCI, PS/2 key input, PIT interrupts, thread scheduling, virtio read/write/restore, TTY directory isolation and exact screen restoration, serial I/O, echo, Ctrl+C, raw, isolated #UD panic
```

## 全量日志 SHA-256

```text
426bd4ff1ba8c3c9e9c1dd04df7e74f655b991e3f818dc453ce40636d47eb57a  run.log
ede0a183db6aba672c7a005cb1b96609d5a4e656dcf1e99fe13f41e5fadd6ded  smoke.log
b067a0ad75543aeb35349383d07621c6d14b35c6d110f4204178c83400e9978b  smoke-launch-failure.log
0bafa7b8e7a35d7675a0d7d5e310392a07381abf92ccf442b8e08185aa972771  baseline-uefi-serial.log
60e961e5e8312891c59fbc68f77ca0b689e0f19ddec033bc83d7afd0f35deae8  baseline-uefi-kernel.log
591d97856a89a5cee45a009315e121cbaf59c6a134460f103979ad1bf5e0a0f0  baseline-uefi-qmp.log
ac7063b46844def66940848606f20e1a532e29477f0cf08316b3c0a638a44410  baseline-uefi-stderr.log
7dac4f206e0e8b4785ad2f7c1383724495d2ef8846da234ff572321e1448a5eb  candidate-uefi-serial.log
60e961e5e8312891c59fbc68f77ca0b689e0f19ddec033bc83d7afd0f35deae8  candidate-uefi-kernel.log
c1cec7b144f1d0658b2f247faddde80fa5d7f3ef4391151aef60de56ec12223a  candidate-uefi-qmp.log
ac7063b46844def66940848606f20e1a532e29477f0cf08316b3c0a638a44410  candidate-uefi-stderr.log
f628481ce0a0ce272205c1c1749aaa5312e0ac17f2000aa16c46151a1930d89b  candidate-bios-serial.log
dd8dd9464ebfe5bc1c4d0d012a5c93f03255757d335d89501cfdb2ee402a34a2  candidate-bios-kernel.log
41318ab7da2e0e755b00899114ef09d7f60fe9a8a21238517b0b8eb4f631c24f  candidate-bios-qmp.log
ac7063b46844def66940848606f20e1a532e29477f0cf08316b3c0a638a44410  candidate-bios-stderr.log
60e961e5e8312891c59fbc68f77ca0b689e0f19ddec033bc83d7afd0f35deae8  first-attempt/baseline-uefi-kernel.log
40e0c9aa9926c6524b89154c30806a7cf89d6a3732d876206ccf5c8513b0b9bf  first-attempt/baseline-uefi-qmp.log
1403d6384a6c3f9f611b2887be248e258c821e230450a4b17d3d6e696face8c3  first-attempt/baseline-uefi-serial.log
ac7063b46844def66940848606f20e1a532e29477f0cf08316b3c0a638a44410  first-attempt/baseline-uefi-stderr.log
b451eaabdb380603ef1f0eb354f21f376b8b73984ff3a30c888d166b257fe4b1  first-attempt/run.log
60e961e5e8312891c59fbc68f77ca0b689e0f19ddec033bc83d7afd0f35deae8  first-candidate/baseline-uefi-kernel.log
8bf948e9990942dc57ca10b8c37ba4c6fa8efa265a17c56c3b9c8765b423f986  first-candidate/baseline-uefi-qmp.log
0bafa7b8e7a35d7675a0d7d5e310392a07381abf92ccf442b8e08185aa972771  first-candidate/baseline-uefi-serial.log
e89201077ada6b3d2d6a1b606bd14d5e0fe8d29933c68fe37d59ac7531cf75f2  first-candidate/baseline-uefi-stderr.log
dd8dd9464ebfe5bc1c4d0d012a5c93f03255757d335d89501cfdb2ee402a34a2  first-candidate/candidate-bios-kernel.log
df6be820e3a02d9c4402057a00ef7825d42503401c45a012165e94b2e0c611c6  first-candidate/candidate-bios-qmp.log
d3c12208f85f4a88e3badb5f5cb7e5b0daad6ddeadf3d2f65d036c4ed6730b2e  first-candidate/candidate-bios-serial.log
e89201077ada6b3d2d6a1b606bd14d5e0fe8d29933c68fe37d59ac7531cf75f2  first-candidate/candidate-bios-stderr.log
60e961e5e8312891c59fbc68f77ca0b689e0f19ddec033bc83d7afd0f35deae8  first-candidate/candidate-uefi-kernel.log
e85a2a18cac39c3edfd810ea8c69663ac72ebdf447c7b0d78b33cb4ca2fd6aa7  first-candidate/candidate-uefi-qmp.log
7dac4f206e0e8b4785ad2f7c1383724495d2ef8846da234ff572321e1448a5eb  first-candidate/candidate-uefi-serial.log
e89201077ada6b3d2d6a1b606bd14d5e0fe8d29933c68fe37d59ac7531cf75f2  first-candidate/candidate-uefi-stderr.log
8815b43dd5f3346a44db98202a80c1646b42c3bf558699cb98ad5ed35be9f32a  first-candidate/run.log
03ff8fc0ac0aeb6e539c0b77e05baedfa77269840a81908f0fd4654e5e9835fd  qemu-serial.log
358d35537715802db74094891bda1ef4e263cdd1f5aa2977a102a9fa12eab8b7  qemu-kernel.log
e3e62ed93be9b660455be6b3e627eee5942d141be516137c39012edafaf3110c  qemu-qmp.log
e30350d29d5ca83d8ea926a8523b5ce63d0ff8e1f7db1424e93a350d65a97087  qemu-stderr.log
aa156c7d0adccd07425fc21998168713225ee2f7c35320a835c548146aafeba7  qemu-bios-serial.log
6b7a15c866745b627f540e61b81090c6ec7c71d0f8cd03df4bc4bd4925ae0a07  qemu-bios-kernel.log
8ad0e2aac6d2d8dd087a3b7d37a6e0c6e92c0b9f035cb19c6e02a1067a27997f  qemu-bios-qmp.log
38e854ae1d53f01ed911d476f5023107bf5b2e94ba6792bc7702433967fb6fab  qemu-bios-stderr.log
118d820907c6b67547421ec77fb4761eb5685f78512278d8311063b2cc44cb51  baseline-uefi.png
b620c8330adff987740c637c69ba652ffa0b318565add7bcdd5593a86cc5d518  candidate-bios.png
28b9e92dcd4a7542020d93e8122b0621b042fe00ea71b99a6a234f918034b434  candidate-uefi.png
38bcf05127e00e5ab9fc8f3c280b99520e2c0e76b67ba50f364fc3414dde950a  root-meta-scoped.py
```
