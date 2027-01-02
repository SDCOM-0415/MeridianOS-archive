# 真实根卷首读：合并复核 R8 与单块复核 R1

北京时间 2027-01-03。基线 `10ae09d50fa4e1d7a0e64f61b0cb497ba50d113c`，QEMU 10.0.13，q35/TCG、单 vCPU、256 MiB、无网卡、顺序独占冷启动，无键盘输入。本批两档分别全量验证介质、各次使用新一次性独立核准；两块不同开发盘均为只读布局 A。按固件分三对，先后顺序 R8→R1、R1→R8、R8→R1。R1 仅在**本地对照**把 `confirm_runs` 的 `n < 8` 改为 `n < 1`（patch SHA-256 `faaec330a8b48ee855e9178b5be1f64b5fb86a98d81d5bdcec824255366ef54e`）；不改 deadline、页摘要、设备复核、错误路径或准入，不推送该改动。它保留同一现有批读 API；与旧实现只在请求粒度可比，不是复建原故障。

| 配对 | R8 分段（总 tick） | R1 分段（总 tick） | QMP 全窗盘读 R8/R1 |
|---|---|---|---:|
| SeaBIOS 1 | 0,7,0,1 (8) | 0,17,0,1 (18) | 9609 / 14540 |
| OVMF 1 | 0,6,0,1 (7) | 0,13,0,1 (14) | 8130 / 13453 |
| SeaBIOS 2 | 0,15,1,1 (17) | 1,22,0,2 (25) | 9859 / 14932 |
| OVMF 2 | 0,21,0,2 (23) | 未输出计时：init 退出 | 8255 / 10986 |
| SeaBIOS 3 | 1,13,0,2 (16) | 0,25,0,1 (26) | 9699 / 14148 |
| OVMF 3 | 1,8,0,1 (10) | 0,18,1,0 (19) | 8380 / 13453 |

R8 共 6/6、R1 5/6 达到真实服务就绪和受保护登录提示。五对有完整四段的冷启动，R1 首读合计慢 **7–10 tick**。差值含附增的每批设备复核、队列/DMA 等，不能换称纯 I/O 或从整窗 QMP 盘读推测首读请求数。所有窗口对目标盘写操作／字节为 0；SeaBIOS 0 flush、OVMF 6 flush（含固件）。每次读前后盘摘要一致，R8 `7f0a269e111d0d1e361ffb9b6c222f16e5dad938df802e902ac24c9d614d9dbe`，R1 `ad9b71746266dc02fa31f966dec350bf34551635d2cebb4e23e45d835eb4f408`。

[OVMF 单块失败截图](ovmf-single-not-ready.png)显示 `Console isolated`。组就绪未出现，诊断显示：

```text
INSTALLED: init task scheduled; awaiting service outcome
INSTALLED QA: mount replies 7
INSTALLED: init departed; reason=257 code=9; stopped
```

位 1/2/4 分别确认首 READ、mountd READY SEND、init 针对 mountd READY 的 RECV 已交付内核成功答复，**不表示 init 已完成用户态验收**。退出码 9 是“就绪未确认”，本次未记录具体哪一个服务及原接收状态。没有证据表明这一轮在首 READ 超时；不能把它等同于历史 Legacy 首 READ 第二次 pending 超时。这轮仅证明现行合并读取对首读预算确有贡献，且找到一处需要区分的服务就绪失败。旧 `914454b` 的可访问源码是逐块复核及逐位 GPT CRC，Virtio 已用另一种 64 字节批拷；无原介质精确重放或其他两项的单变量证据，历史根因仍未确认。

构建：与[首读计时批次](../root-dev-first-read-timing/RESULTS.md)同一命令和依赖，R1 应用上述单行对照后重建 `installed-root-programs`，原 early.img、五个 ELF 和 TTY 资源 SHA-256 与 R8 一致。两个独立目录用同日期、UUID、hash_seed 和合成记录制备；双盘的 ROOT 原始区间仅第 302 个 4 KiB 块不同，对应 D-029 清单中的内核摘要；各自的 PE 另经对应包的 `verify-system`。严格 GPT/ESP/Legacy、原版封存工具、空账户槽、e2fsck -fn 均通过；输入与制盘物不归档。运行原 `run.py`，对两档各自钉死前置盘摘要并随启动换一份一次性材料。R8 PE SHA-256 b1da16fa0c81565894c5484ccc7e0e495744a45b91ac25b124b6e66bc1e30587；R1 PE SHA-256 948427fa4a3e42e32af4ca8daf7d4acb1f1b0576a54e3751c47e53e9d263d5ba。只保留一张失败图；所有成功图与[上批相应固件图](../root-dev-first-read-timing/RESULTS.md)字节相同。没有正式登录、会话、HOME 写入或跨重启验证。

## 原始日志 SHA-256

```text
2c6e834401ab7911408b513315c144493b5e8c0f206d3669ad2bf6e119244d4d  base/bios-1/serial.log
baf83e3a3401cb169b47e914d243dfed365000c781331c7eeff6d551c8183978  base/bios-1/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  base/bios-1/stderr.log
8c9d01ccd3db1b6c6e3d15a52357f62d8ffc828a3b8fa9f46544d993ef40ff4d  base/bios-2/serial.log
e9a0b2a706d4e32f00a22b51d792d2f54821c8efd6704bd2a3c6b305e38c36a4  base/bios-2/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  base/bios-2/stderr.log
4f310594476eb3b4f6c89a99f75f5ae9e7fd97c48531e7fa0b6e19a4238a8a36  base/bios-3/serial.log
71eda846e51c605a7b20c875ad50cd63cbec573b4df8ce67a435b52bb98ff880  base/bios-3/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  base/bios-3/stderr.log
9b51d19cb8679f7177fa6e23a9d9d82c5e1d6513d3db555c124ba78cbeb77e99  base/uefi-1/serial.log
f8194288264a77e8792c0198f42ea5c8070171b25c031a057d954bf2afc53637  base/uefi-1/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  base/uefi-1/stderr.log
ae365e9c4573653300f66073e2a08ec988e2d912271aaf05517dd473a341fea1  base/uefi-2/serial.log
4daec9f39ed514fd415a4444b8845bcd2a84e79bbc473b7da3f08b117a1436c4  base/uefi-2/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  base/uefi-2/stderr.log
105c6508353a071f4225a8d9884e160ad003595ab5b63fb493a70ab2a6733378  base/uefi-3/serial.log
7199d678a4f3d1013658d47fedecc44031979b4f8388d215e90ca475ba18559c  base/uefi-3/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  base/uefi-3/stderr.log
4bd050cb64a80978e67454cc1d1f0b73c9168865f6fdaa89dde1f1d74eb2c2c2  single/bios-1/serial.log
19d3ec688eb4a4b4b2e095d20f9c5fc49eb78e4df164167ab1b3c9f9bcfd716d  single/bios-1/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  single/bios-1/stderr.log
bd172759cfdc1991e6914155b8781f63a38f45f6c83a168c1ed7243e7e19d353  single/bios-2/serial.log
6dc70c2604f9e47bad9df40b08b7f9f1fae8e5543374e7c428a8e4ffce0315ac  single/bios-2/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  single/bios-2/stderr.log
cc75b38b741235f93037f0a79db69d2ee6e9611599a5401778a01fee9c68e791  single/bios-3/serial.log
d69ed055a6662ea71775008ba95046500511e338871f84b63fe90e8c434dad0e  single/bios-3/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  single/bios-3/stderr.log
615a101aeaabda584b5d0fa01e5e2b3758c25cba91d8af83c3cf481b6375b706  single/uefi-1/serial.log
c0e8144ad41a42668ec2965e3209b9d2f7d1fecf6e146feb3eaf050193a2380b  single/uefi-1/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  single/uefi-1/stderr.log
b47a784036e0fe8edc339dcdc50ed047de7251cbc0d218cc351ee0864efaa45f  single/uefi-2/serial.log
22255ccbcbb7b5bc5732ed877f45ac635c3b49e6b5fb93f11228b4c3bccf91da  single/uefi-2/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  single/uefi-2/stderr.log
a6784645bde41c1be6cf0b1bdadd624f02fc6734a207f1703fe80f645a3ed906  single/uefi-3/serial.log
3aeb08e37a97c1a80e8814611e5e7a483d8d2561414b0c31b67cedc3786962c0  single/uefi-3/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  single/uefi-3/stderr.log
f0f1ad08ddff8ebcc41561ff228b5aadffce9f32aa7c76b9fdc79556dadc0df9  single-build.log
1621cea9854ce6934f41ecab7782e967cc6003ebdeb8605e071e0b695e07d3ff  base-preflight.log
7c87f85706249649e5b3a32ee4999d2188fae8fdb6f31e0cca8d12c776466589  single-preflight.log
15e0fc0dc7770466374ff99122a559a18d990030c030dea4c38c38a99b80e3ea  single/uefi-2/screen.png
```
