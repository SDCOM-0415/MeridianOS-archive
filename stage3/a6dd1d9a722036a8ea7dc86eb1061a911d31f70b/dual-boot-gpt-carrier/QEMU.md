# A/B 同盘 GPT 维护引导：SeaBIOS / OVMF

2026-12-28（UTC+8），主仓 `a6dd1d9a722036a8ea7dc86eb1061a911d31f70b`，引导模板最初候选树 `8c79e0aca1401ce25ee03428c77e160a0860e8ed`。本轮只验证公开维护版引导和只读元数据查询，不把惰性夹具当成部署载体。

- 独立容器运行 QEMU 10.0.13 TCG（QMP 核实 KVM 未启用），q35、1 vCPU、256 MiB、无网络。每次只挂同一正式 SHA-256 的一个合成普通文件供来宾读取，QMP 查明数据盘 `ro=true`；UEFI 的 NVRAM 是私有临时副本。没有第二启动盘或 ISO，也没有真实系统盘。全量盘哈希在各轮前后相同。
- A 为 128 MiB、ESP + ROOT；B 为 192 MiB、ESP + ROOT + 独立空 HOME。两种固件载入该盘同一份、无 `.mrdroot` 的公开维护 EFI（SHA-256 `16ce873de64ece104d0c39ad35317af49d85285959f647f8362eae387872c6b4`）。它不是核准部署映像；CRC32 用于检测偶然损坏，不构成签名、Secure Boot 或授权证明。
- OVMF 使用传统 Virtio 接口、`bootindex=1`、`strict=on`。两种布局按同一 PCI 路径进入已有维护 TTY，得到各自实际 GPT 项，按合成 PARTUUID 查看非空 ROOT；B 同时验证空 HOME 的只读元数据。
- 第一轮 SeaBIOS 附同一个只读传统接口盘，未见二阶段串口且超时；补抓屏幕为 `No bootable device.`。去掉 bootindex、采用 `order=c,strict=off` 做同样只读重试后，两布局的 debugcon 均显示 `queue size 1024 > 256`，QMP 记录该盘 `rd_bytes=0`、`wr_bytes=0`。该失败发生在读取 MBR 之前，不计为来宾启动。SeaBIOS 传统接口的队列限额校验参见[上游 1.16.3 virtio-pci.c](https://github.com/coreboot/seabios/blob/rel-1.16.3/src/hw/virtio-pci.c#L318-L340)。
- 成功的 SeaBIOS 重试使用同一只读盘并令设备保留现代和传统接口（`disable-modern=off,disable-legacy=off,queue-size=128`，不设 vectors/bootindex），`order=c,strict=off`。SeaBIOS 采用现代队列，日志实证进入 `0000:7c00`，串口出现 `BIOS stage 2 (GPT ESP)` 与长模式交接。内核重新枚举传统兼容块接口，A、B 分别报告两项、三项分区，ROOT 和 B 空 HOME 的 UUID/几何/根目录元数据均正确。

| 合成布局 | SeaBIOS | OVMF |
| --- | --- | --- |
| A | [冷启动与 ROOT 查询](A-bios.png) | [冷启动与 ROOT 查询](A-uefi.png) |
| B | [冷启动与 ROOT/HOME 查询](B-bios.png) | [冷启动与 ROOT/HOME 查询](B-uefi.png) |

没有实际部署根切换、系统服务启动、普通账户或登录、持久卷写入、真机或 Secure Boot 验收；不勾选路线图。四张 PNG 均来自对应实际成功来宾；失败留关键日志和 SHA-256，不附截图原始帧、磁盘或构建物。

## 复跑

按宿主说明准备同一合成文件。选择同一 QEMU 与匹配 OVMF CODE/VARS。用项目固定并逐文件核对的工具提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 中的 qemu.py；下列两个命令在各自独立的输出目录执行。首项脚本会保留传统 SeaBIOS 失败为非零退出，不能把该退出作为 OVMF 的结果；后者只运行两组 SeaBIOS transitional：

```sh
PYTHONPATH="$TOOLS/scripts" python3 -B "$EVIDENCE/dual-gpt-scoped.py" "$FIXTURE"
PYTHONPATH="$TOOLS/scripts" python3 -B "$EVIDENCE/dual-gpt-bios-transitional.py" "$FIXTURE"
```

整盘 SHA-256：
```text
08516897906fcf0696917aca9f01629387c6b73233ea596054b65048f21b5cad  A.raw
3ed5bd831885e1a04f282dcefa56fc91279c7b0b6c4225697fe3573784a4527d  B.raw
```

串口与固件摘录：
```text
GPT: read-only disks=1 partitions=2 shown=2
ext4: read-only UUID=619dcce2-330a-4110-9d98-7f342c00d731 blocks=16384 bs=4096
A-uefi: PASS same-disk cold boot and metadata, no mount
GPT: read-only disks=1 partitions=3 shown=3
ext4: read-only UUID=619dcce2-330a-4110-9d98-7f342c00d731 blocks=16384 bs=4096
ext4: read-only UUID=c261420d-d4b4-479f-91a2-5b1aa0e65029 blocks=16384 bs=4096
B-uefi: PASS same-disk cold boot and metadata, no mount
Meridian OS: BIOS stage 2 (GPT ESP)
BIOS: long mode handoff complete
Meridian OS: BIOS stage 2 (GPT ESP)
BIOS: long mode handoff complete
GPT: read-only disks=1 partitions=2 shown=2
ext4: read-only UUID=619dcce2-330a-4110-9d98-7f342c00d731 blocks=16384 bs=4096
A-bios: PASS same-disk cold boot and metadata, no mount
GPT: read-only disks=1 partitions=3 shown=3
ext4: read-only UUID=619dcce2-330a-4110-9d98-7f342c00d731 blocks=16384 bs=4096
ext4: read-only UUID=c261420d-d4b4-479f-91a2-5b1aa0e65029 blocks=16384 bs=4096
B-bios: PASS same-disk cold boot and metadata, no mount
```

## 全量日志 SHA-256

```text
3bd6d17775bef66888869745ae2fcc00e7885fe63d1055dd0d2c2c381a8df986  run.log
20b40d9468b864bb6120c4cf4cfc492d5f0ed6a278e656f3a094c8d9ad9f2ad4  A-uefi-serial.log
177651da97502edd1ae1293acde21ea5f79fed28b9914b765d3d7cbfda0b7820  A-uefi-kernel.log
80628728b835864bb7b96d1ed7f12b32d894e8eb5218aa1cf7b2cbcb6aa9c215  A-uefi-qmp.log
e89201077ada6b3d2d6a1b606bd14d5e0fe8d29933c68fe37d59ac7531cf75f2  A-uefi-stderr.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  A-bios-serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  A-bios-kernel.log
c62a53030124eb1c0a0a41b0dcb223d3c6b758045318b231b47332e9948a6113  A-bios-qmp.log
e89201077ada6b3d2d6a1b606bd14d5e0fe8d29933c68fe37d59ac7531cf75f2  A-bios-stderr.log
151ed6b21903d290a46d4b04ff2fec2f3caff62dd358217e0759b933c4222661  B-uefi-serial.log
177651da97502edd1ae1293acde21ea5f79fed28b9914b765d3d7cbfda0b7820  B-uefi-kernel.log
dec1335c7dcc6df75f58cab79e5ccc6fdd5b7142c34aeb66e98ab21d06f7a7a8  B-uefi-qmp.log
e89201077ada6b3d2d6a1b606bd14d5e0fe8d29933c68fe37d59ac7531cf75f2  B-uefi-stderr.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  B-bios-serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  B-bios-kernel.log
262bada07c947ee83a6f36dbf029ecf3e472ec2fc202af85de8aeb761d037f20  B-bios-qmp.log
e89201077ada6b3d2d6a1b606bd14d5e0fe8d29933c68fe37d59ac7531cf75f2  B-bios-stderr.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  initial/A-bios-kernel.log
8095d441f5b7df6a7c56737d23cfd95c8cac8d89667d65e8a258d63e432ce6d6  initial/A-bios-qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  initial/A-bios-serial.log
ac7063b46844def66940848606f20e1a532e29477f0cf08316b3c0a638a44410  initial/A-bios-stderr.log
5e30e3936834e279bb8c89421e2d736a0470624622317333d7c3886026ad68ab  initial/run.log
c2339aacc39e832a516c9cd4ca87c4d5aaea7d8e24fcd69356a7c373fb3e7b55  bios-retry/A-bios-debugcon.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-retry/A-bios-kernel.log
32a49f0e2b3f1b1b0357136ed38e1b9b67eb72f12ceec9006de26c16b4bd8523  bios-retry/A-bios-qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-retry/A-bios-serial.log
ac7063b46844def66940848606f20e1a532e29477f0cf08316b3c0a638a44410  bios-retry/A-bios-stderr.log
c2339aacc39e832a516c9cd4ca87c4d5aaea7d8e24fcd69356a7c373fb3e7b55  bios-retry/B-bios-debugcon.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-retry/B-bios-kernel.log
e37790453b6eba45456c0f8954d2c8b15595808f04a42f51ffa470f5ed4788b0  bios-retry/B-bios-qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-retry/B-bios-serial.log
ac7063b46844def66940848606f20e1a532e29477f0cf08316b3c0a638a44410  bios-retry/B-bios-stderr.log
9a44a611e45c1716032175fe27eeedeb73bf32c0a5899fc2244837c099c127ee  bios-retry/run.log
734d2cc1765a175a1d7e327fc17524b546bbdec67140c1988cf6190322f8cfe1  bios-transitional/A-bios-debugcon.log
dd8dd9464ebfe5bc1c4d0d012a5c93f03255757d335d89501cfdb2ee402a34a2  bios-transitional/A-bios-kernel.log
4d175086d7ff8773c31f4c96e96ab4909d5db3db5b8072caf440880ffc42239c  bios-transitional/A-bios-qmp.log
3718add326ff180370bd6280feb082be97f62ae48a5309b9f7772401f38fda4e  bios-transitional/A-bios-serial.log
132aba8d0d682fa533443e557bd994d8331740ea20cf397f2c3672b819836006  bios-transitional/A-bios-stderr.log
922153e1ef422c251919063b5f2be522f75b27f619f4235bbba9d007fb8179c7  bios-transitional/B-bios-debugcon.log
dd8dd9464ebfe5bc1c4d0d012a5c93f03255757d335d89501cfdb2ee402a34a2  bios-transitional/B-bios-kernel.log
e309445a916f934b3b27975c9e976b21f9a6182d836a419b7aab5b9d29ef0b94  bios-transitional/B-bios-qmp.log
62423de291a63fe2e5f342ed72c687c90a8377d99a587aaf8686df143a415ae2  bios-transitional/B-bios-serial.log
132aba8d0d682fa533443e557bd994d8331740ea20cf397f2c3672b819836006  bios-transitional/B-bios-stderr.log
1ad1b7e9ccfe05e85549848a5bd986db61f690238601ed25a57ab48651bb1db0  bios-transitional/run.log
a078d010ef1c6f8a6c0812ef3aa3802a39be09328dfe13f22a23b76309ef4eef  A-bios.png
9e9ee719b205b8b8d3588833fff56889d2abafca0800e424826125f069af786b  A-uefi.png
be59175374f4856b159f5141ce75b28cb29ae131a81c3306fb9d3eb0e04b3a67  B-bios.png
6c94ef323f7bed58fbce05a2ec9bc18379c9f2dcdf1ac1d88cdc68ec067f7e8b  B-uefi.png
19548877ec0b067a9ea9c51b9dafd3a3fcee0d6ab9310ae3ebb4d5deb3c045b7  dual-gpt-bios-transitional.py
9db06969ad7395fbd31eda90d104d517bf53837529af253ff641e96a090fbd73  dual-gpt-scoped.py
```
