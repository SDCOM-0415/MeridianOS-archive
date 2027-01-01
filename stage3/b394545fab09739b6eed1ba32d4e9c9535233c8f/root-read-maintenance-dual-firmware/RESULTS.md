# 根卷首读排查：双固件维护来宾只读卷对照
- 2027-01-01（UTC+8）；主仓 `b394545fab09739b6eed1ba32d4e9c9535233c8f`，树 `a025ad6c2f1bfa74ee04b15ea6beaabfc64fc7c6`，构建和运行未改主仓源码。
- 隔离 Linux x86_64 云容器、独占 QEMU 10.0.13 q35 TCG（QMP 复核 KVM 未启用，无 /dev/kvm），256 MiB、1 vCPU，无网卡。SeaBIOS 与 OVMF 各对 A/B 冷启动，使用标准维护内核、只读 Virtio 数据盘。没有真实设备、部署配置、凭据、ISO、CI、tag 或 Release。
- **支持的结论：4/4 维护来宾从两种布局读取预期 GPT 与 ext4 根目录元数据；非 D-029 根切换、非 mountd、非首读超时修复或登录验收。** 数据盘在每个命令期间 QMP 的写入字节、写入请求、flush 请求均为 0；每轮前后整盘 SHA-256 一致。不能据此排除正式挂载时采样量、授权复核或调度导致的超时。

## 复现
1. 从指定主仓提交干净构建 `make -j4 VERSION=dev uefi bios`（LLVM 19、Rust 1.85.1、NASM）；由 Makefile 按 SHA 校验归档工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。EFI SHA-256 `cafc815f20c3910255fd72678d73bf33d186753ddd19d43fa7df5932dbd2e92a`；BIOS 原始映像 SHA-256 `2f371461ba0985f8171375367554bc122568b435231c5b1d527f7b6c41dd78d1`（复制后补零至 128 MiB）。OVMF 复制变量文件和 ESP 后将副本引导到 EFI。
2. 样本为独立 64 MiB GPT 普通文件（非引导盘）。A 有一个 8 MiB、4 KiB 块 ext4 卷，B 同盘增加另一个独立 8 MiB ext4 卷；只含惰性、非授权文字及普通目录，没有账号。ROOT 分区 `7871ba58-ba76-4d8f-ab2c-412bdf41bdb4`，LBA 2048；HOME 分区 `98711c65-529a-47e7-99c8-02c6dcbc6dd4`，LBA 20480；均 16384 扇区，均 Linux filesystem data 类型。卷内 UUID 分别为 `ccc3eef8-b7cb-4a34-bcb7-1587519162bf`、`1f74abc9-6fde-47f2-82e0-fb64c3b933b2`。原样本 A SHA-256 `3fd5f38408240ad9860ca6cd7a547cf2322f9bd366c47fad452bfddd4fac8f71`；B `2dfbb50e730db0162e298e94c0064ff7425313565cd554473f0a5a79703efb66`。
3. 用 `qemu-system-x86_64 -machine q35,accel=tcg -m 256M -smp 1 -nic none -display none -monitor none -boot strict=on -qmp stdio`。引导副本 `-drive if=none,id=bootdisk,format=raw,file=BOOT -device ide-hd,bus=ide.0,drive=bootdisk,bootindex=1`（BIOS 另加 `-bios bios-256k.bin`，OVMF 用 `fat:rw:ESP` 与各自只读 CODE、私有 VARS pflash）。数据盘 `-drive if=none,id=data,format=raw,readonly=on,file=DATA -device virtio-blk-pci,drive=data,disable-modern=on,disable-legacy=off,queue-size=128,vectors=0`。分别连接 COM1 指令/输出与 COM2 内核日志；QMP `query-block` 断言 data 为只读。
4. 等两种固件各自真实交接标志与 `TTY1 OS:/> `，通过 COM1 输入 `disk partuuid` 和 `disk ext4 ROOT_PARTUUID`；B 追加 `disk partuuid HOME_PARTUUID` 和 `disk ext4 HOME_PARTUUID`。命令前后取 QMP `query-blockstats` 中 data 的计数。完毕 QMP `screendump` 直接输出 PNG，复核分辨率、维护终端前景/背景色并目视核对文字。

## 关键结果与失败记录
- 二者一致：每次 GPT 查询 +5 读请求 / 34,304 B；A 的 ext4 +22 / 131,584 B；B 对 ROOT 或 HOME 的 ext4 各 +23 / 135,680 B。各输出匹配预期的 PARTUUID/LBA、FS UUID、`blocks=2048 bs=4096` 和 `root inode=2 uid=0 gid=0 mode=0755`。B 样本的另一卷参与唯一性检查。以上是维护命令实际 QEMU 块统计，不是正式首读的 I/O 数量或耗时。
- 第一轮四组均通过串口和 I/O 断言，测试总体失败于截图验证错误地要求 >3 种颜色；实际维护终端采用三个有效色值。只修正执行器的截图断言，不改来宾、参数或数据，从冷启动重跑四组，全部通过。截图原始文件均未改动： [SeaBIOS A](bios-A.png)、[SeaBIOS B](bios-B.png)、[OVMF A](uefi-A.png)、[OVMF B](uefi-B.png)。
- 端到端仍缺：同版独立核准的只读部署介质及登记的受信保管方；两种固件分别需记录 init 确实发布、mountd 的 184 B 首 READ 在原截止前返回、监督者实际收到各服务 READY、真实登录提示。若首 READ 再超时，用同轮时序分段区分采样前失败、采样完成后的到期和未发布；不能拿旧版另一次周期 READ 代替首 READ。

## 全量日志 SHA-256（不上传原始日志）
```
636852bcd95e5028c80812da0a75682416e995cf5480924420b4e1e126eddc4b  build.log
4c8d5fabb970736d197e6a11265665d3180e3e854ea2458c599d782d0ad96780  run.log
9ef2e9dfa9180da8ee3cfc906eccd0608a5b1625c888470aa870a80ef8d68f96  corrected.log
e7f0c26bee8ec3a244a43bd9039bd56aa135dae07fbabedd021d91b4c2cbc1b5  initial_guest.py
dbd2b20e4732f7a0b54a95fd68ee19e49d12d8b5f045106a6a5c2d54f334f16d  verify_guest.py
0a7a76661869108de5fa92f6557b152ca81f9bf8a71003054841fe7ebcbf5028  bios-A/serial.log
dd8dd9464ebfe5bc1c4d0d012a5c93f03255757d335d89501cfdb2ee402a34a2  bios-A/kernel.log
be5cd11af45a47e3fc19a7b724a31470fd06cf154c0b5f58ef59bf579756f617  bios-A/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-A/stderr.log
4f598d7247138a830d09635e8aac974fd4070c6d33393fef8c9ab894dc595e51  bios-A/screen.png
0a7a76661869108de5fa92f6557b152ca81f9bf8a71003054841fe7ebcbf5028  bios-A-verified/serial.log
dd8dd9464ebfe5bc1c4d0d012a5c93f03255757d335d89501cfdb2ee402a34a2  bios-A-verified/kernel.log
009b4a29e50ceb05776ea1e338c912e46d63f06afb3ebdf2a1375e460da95ad0  bios-A-verified/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-A-verified/stderr.log
4f598d7247138a830d09635e8aac974fd4070c6d33393fef8c9ab894dc595e51  bios-A-verified/screen.png
f4e1f7686799d8736860ab273bc5eddafcab23bf775979fdc78534539ec64536  bios-B/serial.log
dd8dd9464ebfe5bc1c4d0d012a5c93f03255757d335d89501cfdb2ee402a34a2  bios-B/kernel.log
13a625d312a2c46f7461049039aeeff4d1695f1abb82f8cb0d62dd885c63b7e2  bios-B/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-B/stderr.log
48ffbf3566431bfc343c99faa9d053cc2e329727d3c1c14667a66abbed99e9ca  bios-B/screen.png
f4e1f7686799d8736860ab273bc5eddafcab23bf775979fdc78534539ec64536  bios-B-verified/serial.log
dd8dd9464ebfe5bc1c4d0d012a5c93f03255757d335d89501cfdb2ee402a34a2  bios-B-verified/kernel.log
dffbc72c3e1be5597506c73017fc632cb0f6e4b80d4562870b9471e1add45b97  bios-B-verified/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-B-verified/stderr.log
48ffbf3566431bfc343c99faa9d053cc2e329727d3c1c14667a66abbed99e9ca  bios-B-verified/screen.png
62f756477782d0dff5fbd9d9b36a14f07472acde3ca3fc51fccca9fcab7128f9  uefi-A/serial.log
60e961e5e8312891c59fbc68f77ca0b689e0f19ddec033bc83d7afd0f35deae8  uefi-A/kernel.log
f28164cbe9ad535a5fa5f6d3e351ae0a528ed05ef28aaaa4f3f0370f88a5f46f  uefi-A/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-A/stderr.log
1c3f362563d0b284d1c22c687a1a71e1438093614ecc64f6543e58a2ea46049d  uefi-A/screen.png
62f756477782d0dff5fbd9d9b36a14f07472acde3ca3fc51fccca9fcab7128f9  uefi-A-verified/serial.log
60e961e5e8312891c59fbc68f77ca0b689e0f19ddec033bc83d7afd0f35deae8  uefi-A-verified/kernel.log
d579d5b08aefdc6da12bda636c80a0cb64e0715b3f1fbbcb48eead376279b844  uefi-A-verified/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-A-verified/stderr.log
1c3f362563d0b284d1c22c687a1a71e1438093614ecc64f6543e58a2ea46049d  uefi-A-verified/screen.png
f15319d74984a8a31a35ee1be4c8d80447143733d927f4ceb88d07049c5a3c30  uefi-B/serial.log
60e961e5e8312891c59fbc68f77ca0b689e0f19ddec033bc83d7afd0f35deae8  uefi-B/kernel.log
dfe83ec8a6c651fe779a9636bc706e375669010eed9f8e88589bf93d40bc8be0  uefi-B/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-B/stderr.log
153bd1e36f20817dd72d848552c76561f2d8401db214c5977713f8b3db37b952  uefi-B/screen.png
f15319d74984a8a31a35ee1be4c8d80447143733d927f4ceb88d07049c5a3c30  uefi-B-verified/serial.log
60e961e5e8312891c59fbc68f77ca0b689e0f19ddec033bc83d7afd0f35deae8  uefi-B-verified/kernel.log
de67511265006914e78029b4d154d2605498fdd89dd574f0e1bdaf2bbd2e8b43  uefi-B-verified/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-B-verified/stderr.log
153bd1e36f20817dd72d848552c76561f2d8401db214c5977713f8b3db37b952  uefi-B-verified/screen.png
```
