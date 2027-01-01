# 根卷首读排查：只读采样的 GPT、ext4 与 Virtio 时间分解

- 2027-01-02（UTC+8）；主仓 `0025c882271fb572fd359b3c1e9b7ad638a290ca`，树 `955705028bd1162867a18e033a256dd461a5b6bc`。本批不修改主仓；没有 ISO、CI、tag 或 Release。
- Linux x86-64 云容器，Rust 1.85.1、Clang/LLD 19.1.7、QEMU 10.0.13（q35 TCG，max CPU，单 vCPU，256 MiB，无网卡）。SeaBIOS/OVMF 分别启动 A（ROOT 内 HOME）与 B（同盘独立 HOME），每组两次冷启动，每次八次连续采样，共 **8/8 启动、64/64 次样本**；单启动内样本不是独立冷启动。由于准备也读盘，第一次采样并非第一个设备请求。
- 私有合成盘、无登录资料；始终只读，样本节点 QMP 写请求及 flush 次数均为 0，A/B 每次启动读请求分别 1385/2270，启动与样本盘前后 SHA-256 一致。OVMF 仅另用一次性变量盘。链接映射仅含 `os_installed_lookup_v1`、`os_installed_stop_v1`、`os_installed_sha256_v1` 三个 `os_installed_*` 符号，PE 无 `.mrdroot`；不登记授权、不发布视图、不启动进程或登录。五个 ELF 仅作待核对数据。**不是实际 mountd 首读、服务就绪或登录验收。**

## 测得什么

| 固件 / 样本 | 单次采样 PIT 拍数 | GPT 扫描占比中位 | ext4 回调占比中位 | Virtio 请求累计占比中位 | 通知至完成累计占比中位 | 最慢单笔请求占整次的最大比例 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| SeaBIOS / A | 3–7 | 34.1% | 63.9% | 48.3% | 42.9% | 11.1% |
| SeaBIOS / B | 6–11 | 40.4% | 57.2% | 54.8% | 49.8% | 6.5% |
| OVMF / A | 3–13 | 39.2% | 57.6% | 55.8% | 49.3% | 8.6% |
| OVMF / B | 6–22 | 43.0% | 54.8% | 55.3% | 50.3% | 14.9% |

每次 A 为 11 次 GPT 扫描（55 次读、737 扇区）和 3 次 ext4 回调（40 次读、776 扇区）；B 为 20 次（100 次读、1340 扇区）及 6 次（70 次读、1192 扇区）。未分类请求为零，通知与成功完成数一致。最慢的 OVMF/B 样本为 22 拍，通知至完成累计占 74.5%，单笔最慢占 14.9%。这轮中，慢样本不是由一笔请求单独占据大半时间；**不能外推到历史真部署超时**，也未证明修改 GPT 或 ext4 能修复。现阶段不据此跳过校验、不改截止时间。双固件真实部署仍缺已接入的受信认证后端和独立核准的同版介质。

## 时标与复现

- 仍运行原 `Mounted::check_storage` / `Mounted::sample`。一台 BSP 排他运行，只在临时源码副本测量。GPT 区间只包原 `os_partuuid_scan_v1`；ext4 区间只包已选择分区的 `visit` 回调，包含文件系统处理、块校验及 I/O，但不含分区访问前后的 GPT 检查。两区间互斥。请求区间从队列端口复核前到 DMA 完成解除映射和读回拷贝后；嵌套的通知至完成区间从发布 avail 前到 used、长度及状态检查后，不改变原通知后 PIT 超时起点。嵌套数据不能与外层占比相加。
- PIT 100 Hz，粒度每拍约 10 ms（不是精确毫秒）。占比用同一来宾的串行化 TSC，不换算成主机或物理盘延迟；包含 TCG 与宿主调度影响、时间读取开销。每次 A/B 插入 410/734 个时标，记数与取时在函数返回前结束，全部采样之后才打串口。256 次相邻时标的最小间隔均为 24 TSC 单位，是探针开销下限，不是完整成本估计；未做无探针对照，不减去该下限。
- 从[原隔离采样档](https://github.com/SDCOM-0415/MeridianOS-archive/blob/47274c560b20ce85a43bc9644d00025f53667396/stage3/b394545fab09739b6eed1ba32d4e9c9535233c8f/root-sampler-dual-firmware/RESULTS.md)取已核对的 `observe.c`、`observe.rs`、`prepare.py`、`probe.mk`；从[只读宿主夹具](https://github.com/SDCOM-0415/MeridianOS-archive/blob/1c48d24ce288a30e2ad3ec561826e296c8a685d2/stage3/b394545fab09739b6eed1ba32d4e9c9535233c8f/root-first-read-file-backed/RESULTS.md)取 `fixture.py`、工具摘要与生成说明。各文件和本次三个脚本放临时根的 `qa/`，主仓干净检出放 `repo/`。根下先按前述报告创建只读测试盘使用的 `tools/local`；这是生成无引导、无真实账户的普通文件，不运行正式制盘程序。实际合成盘摘要和旧夹具完全一致。
- 构建如下。BARE 为 Rust 1.85.1 的裸机 sysroot，仅用于首条构建；其余使用含 x86_64-unknown-uefi 的 sysroot。主仓自带工具下载按 Makefile 的固定 SHA 和逐文件摘要验证。

```sh
cd repo
make VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 -j4 \
  RUSTC="rustc --sysroot $BARE" build/generated/os_build_version.h \
  native-storage-services native-init native-mrdsh native-logind
python3 ../qa/fixture.py data
python3 ../qa/prepare.py
python3 ../qa/instrument.py
make -f Makefile -f ../out/measure.mk VERSION=dev REPRODUCIBLE=1 \
  SOURCE_DATE_EPOCH=1798050328 -j4 rootqa
```

- 同原报告为 BIOS 启动 raw 复制后补零至 128 MiB，为 UEFI 使用 64 MiB FAT32 raw 并读回校对 PE；启动 raw 置为 0400。设置本地 `QEMU_PRODUCT`（包含 QEMU、固件和运行库）及独占锁 `EXCLUSIVE_QEMU_LOCK`，从夹具根执行 `python3 qa/run.py bios A 1` 等两轮组合；随后 `python3 qa/summarize.py`。四张 QMP 原始 PNG：[SeaBIOS A](bios-A.png)、[SeaBIOS B](bios-B.png)、[OVMF A](uefi-A.png)、[OVMF B](uefi-B.png)。
- 两次启动器开发期失败计入记录，不计入 8 个成功冷启动：第一回 Unix QMP 套接字创建被沙箱拒绝，未启动来宾；改走 QMP stdio。第二回 SeaBIOS A 已打印 PASS；测试器错把 QMP `present:true`（支持 KVM）认成启用，未完整核对，无截图；修正为断言 `enabled:false`，同时命令固定 q35 TCG，再跑完整八组。未绕过任何沙箱限制。

关键串口摘录：`ROOTQA: PASS tsc_pair_floor=24`；`ROOTQA: HALT no publication no services`。以下只保留完整日志摘要（空文件也照录），不保存全量原始日志。

```text
0e76f02ada08f7f215eb7844f9756db4d3d9eb94ee7e554579426cb857c1c428  native.log
1ab703bf9e6e5318eacb566ecb207540d7ed8858bd8e79f7451d7102fb93296d  fixture.log
5fa2717a8d21806edcc2c2af4179872de406dc7b00a3b196a9de09e16f85b26f  probe.log
f753ff6bfdcfa1f57fc366978f5fde45f347157fd2cc5abf6ef43a8b4972f973  runs/bios-A-1/qmp.log
d075422cf0a2a5bb30b71842ea2a11d3ca82f7370800a61886dd8688ff91f073  runs/bios-A-1/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/bios-A-1/stderr.log
137da010298ae807ba76b98cfa936b05af638525b6de47792540c7da1d1fb0e0  runs/bios-A-2/qmp.log
171539dae6b6ad42e03ec6601fa58ddf7cd4f9232fe7514d2525897a9f2aaebf  runs/bios-A-2/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/bios-A-2/stderr.log
63489681deccb29d7b189b5dda78052b59fdefb78a62261c27a87ff4b95ca4b1  runs/bios-B-1/qmp.log
1b1c3015793770ff36a8c9500e4da928a0308cb219f5c99bc98d2bc84fae4dd7  runs/bios-B-1/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/bios-B-1/stderr.log
ec3f4c7dd0784ca89da53180c39fe999dd56f637b31e67fe265a910ce8934886  runs/bios-B-2/qmp.log
b20ca7c790de3429dc893b9367f30a2c22b722e2a41ea128feaf2c4819f4741c  runs/bios-B-2/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/bios-B-2/stderr.log
653c3fb6029b78ef5854acfeb8b30f4f286cf1b00e28a4ad8ece71b435c7bf21  runs/launcher-kvm-assert/qmp.log
1415cd58be7973f630226168c2d0993b487bfc1e65edbb28aef73f033ca630aa  runs/launcher-kvm-assert/serial.log
bd404ab348cedf2c40b23ba6dd25cb3781a2678ab75c056e8c36b83962f015d9  runs/launcher-kvm-assert/stderr.log
8c2862f1b6dbbdc3b7d00350fc37b16849676200fd60a4e7b2ab0a1d229606fb  runs/launcher-rejected/stderr.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/launcher-rejected/stdout.log
d7c2ad5f7e195903c4874a1a319b7abfa29df92c0ac73cf9ae07a38260aaf5b4  runs/uefi-A-1/qmp.log
856054f3c0fa497f336161fa7300f76c9cca7f722a737d5eabc36b1ea57659e9  runs/uefi-A-1/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/uefi-A-1/stderr.log
5a9182a438f99135744d6d6ab054bd1169d63ddc6f34abf1f182ab3d786ed534  runs/uefi-A-2/qmp.log
1841fd86c692fd6e23e84ecba58aa5a2fe2f9a3a835243232fee2ddc46533ef5  runs/uefi-A-2/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/uefi-A-2/stderr.log
e3b9997ae9e2437ef7f63bbdab8fe14fafed2ebbe19287a4529770da9b856602  runs/uefi-B-1/qmp.log
2b30b98e74b5674a32c2693a918c3b45c2b8a3e93e1f816c3fd0c32727317b1d  runs/uefi-B-1/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/uefi-B-1/stderr.log
4f02bcd50d87b5cf37fb1110739d3bf14d5a396a79ae76400cdba947f7a9a982  runs/uefi-B-2/qmp.log
eb9f73d5b88358087b94af30fabae84fed7dd42bf70e63576417015afc6b9979  runs/uefi-B-2/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/uefi-B-2/stderr.log
```
