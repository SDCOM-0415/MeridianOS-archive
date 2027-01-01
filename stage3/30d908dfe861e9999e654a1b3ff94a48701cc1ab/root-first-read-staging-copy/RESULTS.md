# 根卷首读：仅部署只读 Virtio 的暂存拷贝优化
- 2027-01-01（UTC+8），主仓 `30d908dfe861e9999e654a1b3ff94a48701cc1ab`、树 `7eab35341f1529684fc047bb41d415b9185cfaf0`，基线 `b394545fab09739b6eed1ba32d4e9c9535233c8f`。候选 `virtio_blk.c` 与最终提交同一 SHA-256 `dfdd47d46c6e7e1c08dbfa1d50c332f93a79cc7ffc05406affae21319c5ea4de`。主仓仅该 C 文件及主题文档变化。
- 只替换首任务部署档的两处整扇区拷贝。不改普通/Live 路径、反陈旧预填、DMA 映射/完成顺序、读请求或期限。主仓 `make VERSION=dev -j4 all check` 通过（23 Python 测试及宿主程序），完整日志 SHA-256 `563355c87e46311af091458aa10b9429e3023ed1dfbc14c743f887f4160022ba`。无 ISO、CI 触发、tag 或 Release。
- [宿主证据](host/RESULTS.md)：原版和候选两种编译器各 49/49 实际请求回放，DMA 故障注入各 581/581，另有独立 C 拷贝边界与保护页测试。只读限制不变。构建和夹具误差/失败详见该报告。
- [隔离捕获基线与复现档](https://github.com/SDCOM-0415/MeridianOS-archive/blob/47274c560b20ce85a43bc9644d00025f53667396/stage3/b394545fab09739b6eed1ba32d4e9c9535233c8f/root-sampler-dual-firmware/RESULTS.md) 上，运行完全相同的两个采样调用；唯一功能变量是上述拷贝。新补丁不是历史首读超时修复的证明。

## 双固件对照
SeaBIOS 与 OVMF，各布局在两档各一次冷启动，每次八对连续采样，采完才打印，测试盘完全相同且只读。以相同 q35、TCG、256 MiB、1 vCPU、无网络、排他逐次运行；A 先原版后候选，B 先候选后原版。样本结果为整数 PIT 拍；每拍约 10 ms，不是纯设备延迟。表中的八对为单次启动内重复，不是八次独立冷启动。

| 固件/夹具 | 基线连续两次采样总拍数 | 候选总拍数 | 中位 |
| --- | --- | --- | --- |
| SeaBIOS / A | 7,7,7,6,7,8,8,7 | 9,8,7,7,7,8,8,6 | 7 → 7.5 |
| SeaBIOS / B | 15,13,15,16,12,13,12,14 | 11,10,11,11,11,10,11,10 | 13.5 → 11 |
| OVMF / A | 10,10,18,10,9,9,11,9 | 8,10,8,10,7,8,8,8 | 10 → 8 |
| OVMF / B | 16,19,17,16,16,14,14,17 | 14,15,11,11,11,10,12,10 | 16 → 11 |

全部 64 对完成。每对 A 固定 95+95 笔、B 固定 170+170 笔；每盘全量读请求 A 2145、B 3630，QMP 写/flush 均为零，前后盘摘要一致。候选 B 的两种固件本次均较低，A 未呈一致收益。单启动内有抖动，不外推性能阈值。候选再重复两项拒绝对照：SeaBIOS A 启动器配 B 数据盘，stage=12；OVMF A 遇删除备头的测试副本，stage=11。真实拒绝、未发布服务，两轮写/flush 同为零。

## 复现补充
用隔离复现档中的 `qa/{observe.c,observe.rs}` 与原只读样本，将本批 `qa/{batch.py,batch.mk,copy.patch}` 放入同一夹具工作区的 qa，保持 repo 为基线；裸机 sysroot 用于五个 ELF，以下用 UEFI sysroot。只允许诊断介质，不接账号、实盘或正式批准。

```sh
cd repo
for variant in base8 copy8; do
    python3 ../qa/batch.py "$variant"
    make -f Makefile -f ../qa/batch.mk VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 -j4 rootqa
    mv ../work ../"$variant"
done
```

启动、确认只读、取证命令沿用隔离原路径报告；每次等待 8 条 PASS 或预期拒绝和最终 HALT。正例截图只保留布局 B 的四张：[SeaBIOS 基线](bios-B-base8.png)、[SeaBIOS 候选](bios-B-copy8.png)、[OVMF 基线](uefi-B-base8.png)、[OVMF 候选](uefi-B-copy8.png)。
单独宿主复现脚本确认三档生成输入相同，六个 PE 无部署槽，输入记录单比特变化各拒绝，补丁多一字节拒绝。完整构建日志 SHA-256：基线 `371bd0ef8236700fe9ead47bb74b0adcbf79559dce4b25d3fc19714b91d0ffec`；候选 `ddda62dfb2ddaad5e51c352e0dcfc497d9c00ad42a946325d850af8e8fe0237d`；预处理复核 `794ad60d5efe579e9a670cfab6e0715520a3771da0adac797291b6700b0bdbfc`。

**仍未验证：** 同版正式部署的实际 init、mountd 首 READ 和原期限、监督者 READY 实收、登录提示。需要同版介质独立核准及受信部署方式。不能用隔离采样或宿主结果替代。

## SHA-256（只保留摘要）
```
1bce17f331d7cbf31a34d33a7caee669282b99a0805ea93f121b4ec203df3522  compare.log
885dce38299e712a86d571bcdcfa725c5e0d033792cf5393a7d67ca7d617c9ec  compare-negative.log
f56ded5099cdf5531396200cfe9ed6431baa3bd0a34f8f8788dfb1efe269464f  bios-A-base8/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-A-base8/kernel.log
15fc216bb3e8e9a042589f9012870e54e0c03421f9c62ddd9c85812d03d74145  bios-A-base8/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-A-base8/stderr.log
9bd562a710d817bc83cd2c981fd0f6c5d22579d8b7af5f2f4ad541642bc68a24  bios-A-copy8/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-A-copy8/kernel.log
a2d5add8cdfb41361d104829f4662c271c578b70d650dbb396cadb8732b9f3ef  bios-A-copy8/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-A-copy8/stderr.log
5b6ec3a64a925bc6a4d77102a24cd65f231743a5f758bbde80d001a8bdbe579a  bios-B-base8/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-B-base8/kernel.log
e88c4607d9888eb4f6a6ad8dc0fc64cdcae4bbfbf476df2b6747238a15776bb0  bios-B-base8/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-B-base8/stderr.log
f72ad812b33670a5b93aa2a19cad493dddd2587439ad533acf6b5637ceae24a8  bios-B-copy8/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-B-copy8/kernel.log
18197c6939ce0810668a83bf15eb0d0043b7ab783adccc02b575583df1b5ba8f  bios-B-copy8/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-B-copy8/stderr.log
c82db43168b27766fa7b5e5c5b5dfec7c647c59d6dd59019ce5ee959d4525719  bios-cross-layout-copy8/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-cross-layout-copy8/kernel.log
219c2fd3c7a31df6d0619de0c16e4d28b193bc6ba33ee1531882669aa6588a56  bios-cross-layout-copy8/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-cross-layout-copy8/stderr.log
cd3a23c946c5a8ba7d8cd88c6ea0b1fcc820b4f1d804d654c3381e4e380eb086  uefi-A-base8/serial.log
680ee9884ed79ac8e0c77745e915b909ce5756abc6360adae52fe26aa415beac  uefi-A-base8/kernel.log
5308d6307f9dea9ad5bdd5c5ea4aaadb3b57f7fdbc31a3615d1cea04f53d0850  uefi-A-base8/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-A-base8/stderr.log
67ed33bc46186731268d24d5f8357a9f0480867e6ab864f7db2e659457970c24  uefi-A-copy8/serial.log
680ee9884ed79ac8e0c77745e915b909ce5756abc6360adae52fe26aa415beac  uefi-A-copy8/kernel.log
f8b6044ba69d70214e679ba965327564abc16f6ec783578715f14a23d8d92db5  uefi-A-copy8/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-A-copy8/stderr.log
2ebcea5f13c1a52f4faac2e9b8ff3d699c404c3535e7da46696f1d2fd3c648c5  uefi-B-base8/serial.log
680ee9884ed79ac8e0c77745e915b909ce5756abc6360adae52fe26aa415beac  uefi-B-base8/kernel.log
c8b6ff45e0d39ac303f99bee6d270343b3c0e9392a0e673b951aa4cec6d8dcc9  uefi-B-base8/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-B-base8/stderr.log
fc1c78925452aafb9ed2db3ca8018adee76f5e88582e3a29d882753f145d0132  uefi-B-copy8/serial.log
680ee9884ed79ac8e0c77745e915b909ce5756abc6360adae52fe26aa415beac  uefi-B-copy8/kernel.log
fbdf913dbf91282982fd507948425c42020d43dc8929199f17acc7f8551a7fac  uefi-B-copy8/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-B-copy8/stderr.log
ca56d56e21cfda7188573e460431d3f39710d3ba9fac957dccfb508e709b31ba  uefi-bad-backup-copy8/serial.log
680ee9884ed79ac8e0c77745e915b909ce5756abc6360adae52fe26aa415beac  uefi-bad-backup-copy8/kernel.log
a7491d07dcb734abf1b220fd7d7ba4266097f498d929dcf2aea7f0ced0b224da  uefi-bad-backup-copy8/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-bad-backup-copy8/stderr.log
9bd562a710d817bc83cd2c981fd0f6c5d22579d8b7af5f2f4ad541642bc68a24  bios-A-copy8/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-A-copy8/kernel.log
a2d5add8cdfb41361d104829f4662c271c578b70d650dbb396cadb8732b9f3ef  bios-A-copy8/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-A-copy8/stderr.log
f72ad812b33670a5b93aa2a19cad493dddd2587439ad533acf6b5637ceae24a8  bios-B-copy8/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-B-copy8/kernel.log
18197c6939ce0810668a83bf15eb0d0043b7ab783adccc02b575583df1b5ba8f  bios-B-copy8/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-B-copy8/stderr.log
c82db43168b27766fa7b5e5c5b5dfec7c647c59d6dd59019ce5ee959d4525719  bios-cross-layout-copy8/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-cross-layout-copy8/kernel.log
219c2fd3c7a31df6d0619de0c16e4d28b193bc6ba33ee1531882669aa6588a56  bios-cross-layout-copy8/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-cross-layout-copy8/stderr.log
67ed33bc46186731268d24d5f8357a9f0480867e6ab864f7db2e659457970c24  uefi-A-copy8/serial.log
680ee9884ed79ac8e0c77745e915b909ce5756abc6360adae52fe26aa415beac  uefi-A-copy8/kernel.log
f8b6044ba69d70214e679ba965327564abc16f6ec783578715f14a23d8d92db5  uefi-A-copy8/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-A-copy8/stderr.log
fc1c78925452aafb9ed2db3ca8018adee76f5e88582e3a29d882753f145d0132  uefi-B-copy8/serial.log
680ee9884ed79ac8e0c77745e915b909ce5756abc6360adae52fe26aa415beac  uefi-B-copy8/kernel.log
fbdf913dbf91282982fd507948425c42020d43dc8929199f17acc7f8551a7fac  uefi-B-copy8/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-B-copy8/stderr.log
ca56d56e21cfda7188573e460431d3f39710d3ba9fac957dccfb508e709b31ba  uefi-bad-backup-copy8/serial.log
680ee9884ed79ac8e0c77745e915b909ce5756abc6360adae52fe26aa415beac  uefi-bad-backup-copy8/kernel.log
a7491d07dcb734abf1b220fd7d7ba4266097f498d929dcf2aea7f0ced0b224da  uefi-bad-backup-copy8/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-bad-backup-copy8/stderr.log
bda37b3756d735e80f2aaa0745d493ee9f9029ae6eea5030e2f27c0d39d1016d  run/base8/usb-bios-A.img
364f1c057670339cf6b24a4de941b8dfb01a860e3212fe9184fbacb3c36a7464  run/base8/usb-bios-B.img
9c0caa2a595fa6849c49d72f31f01043681b5e9f6efa73bb9e1b280606ae4f21  run/base8/usb-uefi-A.img
d307cd03b193db971ce6e842d3a7adddeeedb7caceef9383f71c58ad1114c812  run/base8/usb-uefi-B.img
c4c246f74d6c439d61b1875b63c81bb209d9edcbceceb902270ca269f9cb7e17  run/copy8/usb-bios-A.img
8be23ff62c53b2f7e31172a1da943f825d4ecb8f5d2adcc991b895230fb70a7a  run/copy8/usb-bios-B.img
4f8cb9581c9aa64b0c52d84eb371b947021586070275f3ec5891f2d845e8120e  run/copy8/usb-uefi-A.img
5d77b4e54af77151e2517a2c8f186ba3a1b489f23204318eb08cb63445fd8026  run/copy8/usb-uefi-B.img
a5ec66eacadbf250fbf4dd58fb26c7d14e70d989d6bb028b81773254dabd56ee  qa-work/base8/A/BOOTX64.EFI
3316dd98aaee21eedf264e02b67fb0e3b077d4662db96cf36a9bb197548eaf2e  qa-work/base8/A/bios.img
594028fddd4954c708014d008f9316ce380b41de220902ef7a5dcf101704440f  qa-work/base8/B/BOOTX64.EFI
e9b3c969d10b9536674d6265dce6c912535e125a9b495203a39b92b785c1a1de  qa-work/base8/B/bios.img
1365dd9e77471fe759906054f2bc9b8221358f25fd5dddef4c01be212fb92b1e  qa-work/copy8/A/BOOTX64.EFI
d5962ea692155808c25bc8ea251ef6d486acab3d6b142f7427b077148631afe2  qa-work/copy8/A/bios.img
f5dbe7a3e8c91e3513b9fbe6b7d18d881a03a98bf21e73cba29f8907dd9b38c2  qa-work/copy8/B/BOOTX64.EFI
62c3cadbec03ce99d86d8330ff985830843b5a74c9fd7a1ba67ecfbde34a6d5e  qa-work/copy8/B/bios.img
1faeb09a309441bbf82ecffb8b7766676382b9474231a735b0937382b6210a00  RESULTS.md
c1d7fa5c43087a0450d609a8c89900633bb86f473cc777186b51492890f3af50  batch.py
b86297d0e14f03aed4f4957b589215d36deaf49bb1819f5c85c42b4560765e30  batch.mk
fe0c88baf8d383b3fb50a7f42fe970682e17b0ddb7d66ae2aea5b0480a9d2c08  copy.patch
d4f1ef14a5e0bcc37953a29ff60386e190d425a13386351001633aff0a4ad9fc  recheck.py
```
