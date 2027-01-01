# 根卷首读：细粒度计时的同版对照

- 2027-01-02（UTC+8），主仓 `0025c882271fb572fd359b3c1e9b7ad638a290ca`，树 `955705028bd1162867a18e033a256dd461a5b6bc`。不修改主仓，不打 tag、不发 Release、不生成 ISO。
- Debian x86-64 容器，LLVM 19.1.7、Rust 1.85.1，QEMU 10.0.13，q35 / TCG / max CPU / 1 vCPU / 256 MiB / 无网络。仅同一合成 B 盘（同盘独立 HOME），不执行固定 ELF，不发布根卷/任务，不登记授权，PE 无部署槽，不启动真实服务。**不是 mountd 首 READ、READY 或登录验收，也不定位历史部署超时。**
- 同一次链接只生成一份 EFI；按 `qa/flip.py` 在非写不可执行 `.rdata` 切换专门的一个字节。不是改 256 B 测试根记录、文件树或启动权限。验证 EFI 和两种固件各自的启动 raw 双档都恰好相差这一个字节；OVMF 每次用从同一模板复制的新 VARS。启动盘与合成数据盘原样只读，前后 SHA-256 均相同。
- low 只保留外层 PIT 和既有计数（另保留分组的调用、请求与扇区统计，采样内不执行细粒度 TSC 探针）；dense 保留分组 / 请求 TSC。两档共享原采样、I/O、原期限、CPU 码和 ELF。每次观测八个连续样本，主比较按每次独立冷启动的**首两次和**，同时保留每次启动的全八次最大值；先前的 22 拍出现在第七个样本，不应只看首对。每固件六对，奇数对 low→dense，偶数对 dense→low。每次的 QMP 数据盘都为零写零 flush、2270 次读；每样本 170 笔读均完成，分组计数和扇区均匹配上批。low 验证所有精细计时字段为零，dense 验证完整的层级时间关系。PIT 100 Hz，每拍约 10 ms，不能把隔离 PIT 差当精确耗时或物理设备延迟。

## 结果

两档均 **12/12 冷启动、96/96 次只读采样**，合计 24 次启动、192 次采样。每对仅一轮 low 和一轮 dense。

| 固件 | 档 | 首两次合计拍数，按启动列出 | 八次中的最大值，按启动列出 |
| --- | --- | --- | --- |
| uefi | low | 22, 13, 10, 16, 11, 15 | 17, 11, 7, 9, 6, 8 |
| uefi | dense | 10, 15, 13, 16, 11, 19 | 8, 10, 7, 12, 9, 10 |
| bios | low | 14, 13, 12, 13, 11, 9 | 7, 7, 7, 7, 7, 7 |
| bios | dense | 15, 10, 16, 11, 14, 11 | 8, 7, 15, 7, 8, 8 |

首两次合计，dense−low 的配对差为 OVMF [-12, 2, 3, 0, 0, 4]、SeaBIOS [1, -3, 4, -2, 3, 2] 拍，中位分别为 1 和 1.5 拍。样本有限，差值不能用于估计固定探针开销。

先前 OVMF/B 的单次 22 拍没有在本轮任何一档重现；本轮 OVMF 最大值 low 17 拍、dense 12 拍。低开销运行本身也出现右尾，不能把上批 22 拍归因给探针或某个设备。

这组证据不支持依据上批单个尾值修改 Virtio、GPT 或 ext4，也不支持放宽首读截止。接下来需要在真正获准的同版来宾中，用已有观测区分请求获选、样本完成和 READY 实收；不拿本轮合成数据替代。

关键串口：`ROOTQA: PASS tsc_pair_floor=0`（low）、`ROOTQA: HALT no publication no services`。

## 复现与证据

1. 用[上批](https://github.com/SDCOM-0415/MeridianOS-archive/blob/095fc5dd9431b99915471a87fdab8a1bb89b42d1/stage3/0025c882271fb572fd359b3c1e9b7ad638a290ca/root-first-read-device-breakdown/RESULTS.md)的固定版本夹具、五 ELF、依赖包摘要及工具方法。把本批五个脚本和既有脚本都放入夹具根 `qa/`，主仓干净检出位于 `repo/`。为 B 准备同一数据文件，其 SHA-256 为 `637f1371b624fb9dcc9effa3de8c1afae02ab405de0ea41d70da0b4b55949d52`。
2. 上批 `prepare.py` 和 `instrument.py` 生成临时探针后，运行本批 `python3 qa/control.py`，以下命令从源码目录构建 UEFI 目标（已有五个原生 ELF）：

```sh
make -f Makefile -f ../out/measure.mk VERSION=dev REPRODUCIBLE=1 \
  SOURCE_DATE_EPOCH=1798050328 -j4 ../out/B/BOOTX64.EFI
```

3. 回夹具根执行 `python3 qa/flip.py` 后，用主仓 Makefile 固定的 `scripts/bios_image.py`（归档提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，文件 SHA-256 `99bf82f996c3394a1efa0fef3333a21cb28c0781a139a7201cf55e0c0180976b`）放入 `repo/build/meridian-tools/<固定提交>/scripts/`，运行 `bash qa/boot.sh`。最初尝试直接从单独 EFI 目标取脚本，因该目标未下载 BIOS 工具而在启动介质准备前停止；补取并验摘要后通过，无该次 QEMU 启动。FAT 读回用 `cmp` 校对。
4. `python3 qa/runner_control.py` 从上批固定版 `qa/run.py` 得到新跑具。设置与上批相同的 `QEMU_PRODUCT`、共享独占锁环境变量 `EXCLUSIVE_QEMU_LOCK` 后，依次对 `uefi`、`bios` 各跑六对，例如 `python3 qa/run_control.py uefi B 1 low` 后 `python3 qa/run_control.py uefi B 1 dense`，第二对互换顺序。结束用 `python3 qa/compare.py`。原始 PNG：[OVMF low](uefi-low.png)、[OVMF dense](uefi-dense.png)、[SeaBIOS low](bios-low.png)、[SeaBIOS dense](bios-dense.png)。

全部日志只记录 SHA-256；不上传全量串口日志、镜像或中间文件。

SHA-256:

```text
57dc1c4e798fb18bb9556c85d14fc934c10230b05c3bf7d15f5458342296dbba  native.log
c52cb6cb337c05fe0da21d9fb51362a3dc5c5fb4b7f4ffdaa7495e1480cf2e40  probe.log
01ea12d36220ec4654231d9f482998d16e003ab4dab5bd66c12ccf36695823a6  fixture.log
edf09b6ae0b5ab91da3f3c8d695d5f2d3f0f8493ea6df6416ad1ce306cab850a  control.log
3027b94a87dc0d904bcdb06e421619d5fa111e1faac6dad47caf70801af6a078  compare.log
66cfab614737e44f641af3e77750616fa7ca345e8a4045d4bf3d8cbe32b328b3  runs/bios-B-dense-1/qmp.log
55ec7e2e0bfeb7ffe27d55fe7958b070cddc17d967e13374d9d030d920a5172e  runs/bios-B-dense-1/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/bios-B-dense-1/stderr.log
bc3373fd8090fc7f0a9d51a6be4e255a2e16d5a6f70040b11bb9541b6e58ad97  runs/bios-B-dense-2/qmp.log
ed4caa3d6c72fc7abb3f194ba6c38636ab3878fba4fde9da96610bbaf4a4efb6  runs/bios-B-dense-2/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/bios-B-dense-2/stderr.log
9af3a61f9581cf44b55493cc5b6060ede5907cc017427f2fc2f75db5510c0266  runs/bios-B-dense-3/qmp.log
3b00fc05f38c037cb6cb3a6b2f5cead7eb57e621744b700b89a26f0b45a2f31d  runs/bios-B-dense-3/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/bios-B-dense-3/stderr.log
d7024a729bca51644583b48c0eef29759f0eaa37d92e4336557de13dee45b635  runs/bios-B-dense-4/qmp.log
dd35f8c9aeb762542356ea7739dd5cab9a26daaad4e9f43df2e56fd85d2a89c9  runs/bios-B-dense-4/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/bios-B-dense-4/stderr.log
07dae45338035ceec61b54e5d081a245530e63fafe93e9895c63faa8369b2125  runs/bios-B-dense-5/qmp.log
c5007e715007bcc2dcec36573e5a67191f5c71373547c9a1eb50496415daad48  runs/bios-B-dense-5/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/bios-B-dense-5/stderr.log
5c2c35bd7122bc36c4ed9d8bca3263d3e36a49bb21df7c32fc4ebd8b1749c994  runs/bios-B-dense-6/qmp.log
bbc6b55cf1114ae80a2f338a5705df13a0b221f14a03ae3c437b472b210cc989  runs/bios-B-dense-6/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/bios-B-dense-6/stderr.log
be14e66886dc19ea4a7caae7c3aee791de7e1f40e8d967b8520a936da07b4e7d  runs/bios-B-low-1/qmp.log
7921cdaa69d23b919fa2218afa5a53cd6350c781808df54fc1c9dfb3435ea851  runs/bios-B-low-1/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/bios-B-low-1/stderr.log
2ade16bb336e2ba2d985163b9948edc070b06225a3d996ec70eb2450a7237374  runs/bios-B-low-2/qmp.log
2b61c42618fc0c2dfa9ed0ef9b4daf821a25dd4cee662f936763a069031db81e  runs/bios-B-low-2/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/bios-B-low-2/stderr.log
542a32c98ad761bb8823b9826c2600cf6d1490f29b0671f4a14475f1b4fa6ffa  runs/bios-B-low-3/qmp.log
ffecec000aabc7016595814db5cc2b16f875cefb0544d6bafdad0081eea2acd2  runs/bios-B-low-3/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/bios-B-low-3/stderr.log
6b2e12e85a1637ba24c66893e0c6aa22b61aad6ff4b25b89bd76cabc64f59710  runs/bios-B-low-4/qmp.log
960cb9a5a4aa5295d6a86e386e1267ce74bcdc559fcc404a388411f90050c9ab  runs/bios-B-low-4/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/bios-B-low-4/stderr.log
5d15d4498a8d62c6c2adb80eb627101f9956f40f7897f2b599043da8564406c6  runs/bios-B-low-5/qmp.log
8c4dce79ff3cf74500d4f640a1ad4a6eac4ca2288f2a38e27cf8d43afc6d44c8  runs/bios-B-low-5/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/bios-B-low-5/stderr.log
490287a482058a09839ec7e42c0519348335a0453429bdfbbe0885bb84711f09  runs/bios-B-low-6/qmp.log
9c53e6c9120f840f16a287f00462fd12eff71c1d2351bcaf98b17caf64f839b3  runs/bios-B-low-6/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/bios-B-low-6/stderr.log
f98ee2e37cd0bd3a20d61ee95d79aef78ea52dbefa9b515d0dbd444f5b68190a  runs/uefi-B-dense-1/qmp.log
0b6a3d003774f678ea25a4cdd3584ad25b3c077fb4da7e71b92a30278ae0a75c  runs/uefi-B-dense-1/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/uefi-B-dense-1/stderr.log
fb2ef2cbbfd2aa17a6ac3321e9183bbacb39fb734d2a9b5181a0513bf0765132  runs/uefi-B-dense-2/qmp.log
967a48911d16bb5001306c142d0635216bf02ea010a2f6286b92ce2b92d7e7b2  runs/uefi-B-dense-2/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/uefi-B-dense-2/stderr.log
5e3ba58187dfa89e00005beb7da24255648d28eb9b5d974961a84a472d412b17  runs/uefi-B-dense-3/qmp.log
a5efb6dcb04021332730027baa492e5bf64e6d1741d4e1ff5e981ab601b69689  runs/uefi-B-dense-3/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/uefi-B-dense-3/stderr.log
ba110281b5cd31180037ee47d525eb1493f7f43898cc22d49dce202c54e57400  runs/uefi-B-dense-4/qmp.log
333645c474120b8303ca3f6c7344e1414a3a674a451d901a7f5b878ac7ed635c  runs/uefi-B-dense-4/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/uefi-B-dense-4/stderr.log
e093cb0b49fcf9e6bb8251a1abc492ab567e09d81e3f71df072e04b2b8c929c7  runs/uefi-B-dense-5/qmp.log
753fbca3c0b8b0302052c3db804716742de7f7e09c1ff1d3401c90403b1648cd  runs/uefi-B-dense-5/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/uefi-B-dense-5/stderr.log
12ccff02228a5a5393a192044ed738c594b288d569eb7f3eb0f50a52841eb648  runs/uefi-B-dense-6/qmp.log
9c00ce181b7e9e11b430e7c441f2093193e1d0fbe361853d07419c11c39470a0  runs/uefi-B-dense-6/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/uefi-B-dense-6/stderr.log
0a03f5b26d07afbf90af920b9649e2d8450a7f2348a62683a4faefb15818179d  runs/uefi-B-low-1/qmp.log
55ab821e093d5dfc0c95fe632cb1b4dff22577b178e47dc7deaec0f28c401cfa  runs/uefi-B-low-1/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/uefi-B-low-1/stderr.log
d3f560b9da6b72ab3ff3cdaf85bf86a02799e049d15ad2a181570bb6dd3c8feb  runs/uefi-B-low-2/qmp.log
ec349667b0b5fac5b4c281185b15d709cee26cbd61178283258fa7d056346925  runs/uefi-B-low-2/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/uefi-B-low-2/stderr.log
000f8a829bd56bb61a4842a61acef4aeb003db91ac7f5b965f946c26944c8519  runs/uefi-B-low-3/qmp.log
d5355ae53b824d9c9de8e32ebc4cc64ea19ba8b2c2bdeb2e0ddb844b06fa6e17  runs/uefi-B-low-3/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/uefi-B-low-3/stderr.log
e547d2b77e15c80e60e618396a1c7f402a921d478b76c3fa7b41e36e0ed84736  runs/uefi-B-low-4/qmp.log
209f723d24f060d2d0d4678d5b8f7bbfb416bf1cf1927cdd2098956c0ce42cda  runs/uefi-B-low-4/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/uefi-B-low-4/stderr.log
f0629de4cd0d09c312e14b277f4f3c27366809471a227d41fd2f481a0b03823f  runs/uefi-B-low-5/qmp.log
cb1d61d6c123c3ecacb9a02a144baa15afeb26247bbc923ad31a2b3700559f04  runs/uefi-B-low-5/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/uefi-B-low-5/stderr.log
4b694cffd4079c78e8b7e18035f069d19596efad0f9e43d09a68bcf9556fa736  runs/uefi-B-low-6/qmp.log
cdd3e957475a633aadc5cbd95f9dee0888110f69bf12713d0cc4cf71db4a18ab  runs/uefi-B-low-6/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  runs/uefi-B-low-6/stderr.log
```
