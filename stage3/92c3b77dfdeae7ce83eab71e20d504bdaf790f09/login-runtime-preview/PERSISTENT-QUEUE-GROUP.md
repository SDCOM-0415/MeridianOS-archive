# D-029 只读 Virtio 队列复核：宿主差分及两轮双固件对照

2026-12-27（UTC+8）。**分组路径确实执行，但启动不稳定，不作为修复或阶段验收。** 8 次启动中 4 次到达 init 与三服务 READY；开启时 Legacy 2/2、UEFI 1/2，关闭时 Legacy 0/2、UEFI 1/2。仅测试 A 布局的私有组合，不输入键盘，不测试登录、Shell、持久写、重启、独立 HOME 或实体机。

## 版本与范围

关联主仓 `92c3b77dfdeae7ce83eab71e20d504bdaf790f09`。正式基线上的可选实现仅做宿主核对，补丁 SHA256 `ed1ac1b2f979e62bc629d0ce20e8410a11f4c11150370c28725ff35206b31ceb`，候选树 `bab5601099ea1feab2fac80ac66d118124626a2b`。**来宾并非该树，也没有在后续主仓上重建。**

来宾从已有顺序调整候选 `9356b25bc74f8ab05c359eba926827ddd78d5dac` 开始，依次叠加队列补丁 `ae3b6e227acbeec38ec4cb17256e312949890d42650d901213b9eaf60e5fb718`（树 `70d7db67fa1223c79c9667c40e4974b980ca2cc2`）、私有观测补丁 `5a7eb08c98402bbca2e69a75f18312f9edac827f57e4e92960b7c8bf816cc0f8`；两档实际树均为 `45db40a2b11171e8e9c65c36d2741cb04d881a45`。三次独立索引重放与原树一致。

## 来宾结果

先公告独占窗口。Q35/TCG，单核、256 MiB、无网络，max CPU 强制 RDSEED，双固件 ISO 及传统 Virtio 64 MiB 合成盘均只读。每对先完成 SHA 与权限预检，再用 `ready-comparison A`（实际 `ready-only`）；第二轮同时反转档位和固件顺序。每个固件单独冷启动。

|轮次/顺序|分组|固件|结果及实际观测|
|---|---|---|---|
|1.1|关|Legacy|失败。mount `81 81 82 53`，bclk/rclk 均 1；BIND、首 READ 完成，第一次 READY SEND 在采样后复核超时。路径 6。|
|1.2|关|UEFI|到 READY，`[Q2]`；光盘/磁盘读 911360/28993536 B。|
|1.3|开|Legacy|到 READY，`[Q1]`；光盘/磁盘读 790528/28194304 B。|
|1.4|开|UEFI|到 READY，`[Q1]`；光盘/磁盘读 911360/28993536 B。|
|2.1|开|UEFI|失败。mount `81 0 0 53`，bclk=2；BIND 已返回成功，随后的 TICKS 到限。路径 5 属于 BIND，**未进入首 READ**。|
|2.2|开|Legacy|到 READY，`[Q1]`；光盘/磁盘读 790528/28993536 B。|
|2.3|关|UEFI|失败。mount、device 首轮均 `81 81 81 81`，已分别交付首次 READY；随后 mount 周期 READ 在第二次 pending 复核超时（later=62，activity=12），路径 6。尚未收齐三服务 READY。|
|2.4|关|Legacy|失败。mount 首轮通过，device `81 81 82 53`，bclk/rclk 均 1；device 第一次 READY SEND 在采样后复核超时。路径 6。|

`[Q1]`/`[Q2]` 复用既有 READY 单行，分别代表两个角色首次 READ 样本均只走分组/常规复核且观察到完成读；只统计这两个首 READ，不代表后续。混合、时序缺失或不完整一律 `[Q0]`。失败仅在排空后打印该角色首个冻结区间，路径位 1 分组、2 常规、4 完成读；不得回推其他阶段。

四次失败均在 READY 前 `init departed; reason=257 code=9; stopped`。失败分段原值按 `op cause / spent queue sample io spin peak verify post`：

```text
1.1 mount  3 1 / 6 2 3 3 2 2 2 0
2.1 mount  1 2 / 2 2 6 6 3 2 2 3
2.3 mount  4 1 / 2 6 4 4 3 2 2 0
2.4 device 3 1 / 5 2 5 5 3 2 2 0
```

PIT 100 Hz，分段码 0 缺失、1 为 0 tick、2/3/4/5/6 依次为 1–9、10–24、25–49、50–74、75–99 tick，7 为 ≥100，8 为逆序。SEND 沿用首 READ 的截止点，spent 包括此前首 READ，queue 从 READ 后 TICKS 算起，含发送端工作；sample、io、spin 有嵌套，不能相加。2.1 的 BIND 样本与 io 均为 75–99 tick，2.3 后续 READ 的排队为 75–99 tick。不同失败位置不能归为同一个读盘前超时，更不能根据单次用时、少量通过次数或端口操作数断言提速。

**仅四次成功**取得 QMP 光盘和磁盘统计，两设备均 0 写字节、0 写操作、0 FLUSH，介质 SHA256 前后一致。截图逐一核对，重复 PNG 不入仓：[Legacy](https://github.com/SDCOM-0415/MeridianOS-archive/blob/32907573b2cdd617930b32cb17f9d4eb384981df/stage3/934a5262b2af7aa987b95911e33f95a2539992c4/login-runtime-preview/LEGACY-LOGIN.png) `f745f9dd9214d9a42eb5c7613e1bcacae3dc0d0ce69f410f10ba6dfa36646993`；[UEFI](https://github.com/SDCOM-0415/MeridianOS-archive/blob/32907573b2cdd617930b32cb17f9d4eb384981df/stage3/934a5262b2af7aa987b95911e33f95a2539992c4/login-runtime-preview/UEFI-LOGIN.png) `820c4262c683111d4debfb522f48d05bfc63e4d6467c37c97775e6a6efcaba85`。四次早停发生在脚本等候 READY 时，尚未截屏或取块统计，故无 PNG、无 QMP 写入/刷盘结论；不能由只读参数代替实际计数。

## 宿主与构建

Linux x86-64，GCC 14.2 -O2 UBSan、Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03。单 BSP、协作控制台、IF 开、抢占深度 0、已激活的受保护只读 Virtio 队列才允许显式分组。IRQ 不访问 PCI 配置端口，控制台零优先级切片不因时钟切换；无 AP。单次复核仍逐个选择并读取 `00/0c/10/2c/08/04`，首项不符即停、恢复原 CF8。不跨复核缓存，不修改 DMA、权限、排队、截止或撤销。中断所有者或多核条件变化需重新审查。

- `bash qa/host.sh`：两种编译器共 22 档，每档 8507 例（正常 2240、配置变化 2688、I/O 拒绝 2240、保护条件 1152、固定分区访问 1、逐观察点变化 186）。实装 PCI、Virtio、Rust GPT/切片策略；模拟端口、IF、DMA、完成和时钟，在符合条件的每个配置端口操作后插入 tick。全部观察流逐字节相同。固定访问为 GPT 15 读加 4 个 4 KiB 块，CFC 186 次不变，CF8 保存 186→41，配置端口操作 744→454；并非完整来宾 sample 或时延测试。
- `python3 -B qa/target.py`：正式基线 6 组、私有基线 5 组，各 -O2/-Oz；分组关闭时驱动 COFF 除时间戳外与原件一致。每基线拒绝 9 个越界 C 档、5 个错误 Make 档，同目录关→开→关重编恢复原件。`python3 -B qa/marker.py`：Rust opt 2/z 各 200 例，仅两种完整组合确认路径，其余混合、缺测、失败等均不确认。
- 离线工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，按固定清单校验。两档复用同一合成授权，按 0→1 同目录构建，重新封装各自清单和介质。不是正式全量干净重建。OPT 仅末行 `INSTALLED_QUEUE_GROUP=0/1` 不同。五个 ELF、early、资源相同；临时根树仅 system.manifest 不同。两盘共 5 个 4 KiB 块、206 B 不同，含内核长度/摘要及 ext4 时间、目录哈希种子和相应校验，不能称同一字节镜像。

```sh
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  INSTALLED_READY_TRACE=1 INSTALLED_IO_TRACE=1 INSTALLED_LOGIN_TRACE=1 INSTALLED_INPUT_TRACE=1 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 EXT4_PROBE=1 NATIVE_SESSIONS=1 \
  NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 INSTALLED_AUTHORITY=1 \
  INSTALLED_LOGIN_FILES=1 INSTALLED_PS2=1 TRUST_RDSEED=1 INSTALLED_LOGIN=1 INSTALLED_LOGIN_PIN=1 \
  INSTALLED_QUEUE_GROUP="$opt" installed-root-programs live-resources installed-root-base installed-root-tool
# 预批准的独立合成资料、固定工具链与封印收据另行传入，不随记录公开。
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-iso < root.plan
```

两档 ISO 各 17936384 B，El Torito Legacy/UEFI LBA 34/416，封印 PE 关/开 762368/763392 B。下表保留完整 SHA256；运行聚合按档位和轮次包含两种固件，任一失败则该次聚合非零。串口哈希按上表顺序；2.2 与 1.3 相同。


```text
round1 opt0 FAIL         c190cceaafd50334bde9d24f16d076bd6e2da57984af1150dddd577398c8e259
  serial bios            471af4c4013dd296c277e6f8375aabcd73b21d7c7ca643fdb70936af96580f7b
  serial uefi            95a813d5b0cc40ff5063d09bd9705c3f214b24feb0677c134ef4d9f8afec0208
round1 opt1 PASS         423fddd62fd05ee531a98b53f3642e18a8296c07b137f7d169b5bf1adbebdd8c
  serial bios            d8a5d951dafc55b898f42a8196993474ab13dfd7447d1ff54224ddd54c97f128
  serial uefi            449118cc2dcdd912fc6318d7f3b499e29f8e52b5363e5fb9b4676c4eeed25414
round2 opt1 FAIL         521062d6fd97e0b0f3bd3445e4744a14c2b052b42402b49af2ba1e1620e4c141
  serial uefi            9c0068bd9fac7b79cfd142db7485dc01e5e8625fdfabfda608cb17237025c50c
  serial bios            d8a5d951dafc55b898f42a8196993474ab13dfd7447d1ff54224ddd54c97f128
round2 opt0 FAIL         54a640851836236b804ecd9082c4d359455bd29be2b663cdb47048022ab593a3
  serial uefi            447b2b4fbdf38219c53af00cc4113309385f0e6eaa113ad8857d3f8860e3c308
  serial bios            9e9cde1083a92c8c621944469caab308474d4be83c91e0a18cdb50ff7ac87cfd
opt0 options             6f5e42789e041259c8a21ca166bbefd612b86cccfbea9159fefc49d0db180dc4
opt0 base                1a58676d96b2612e98d037f3a121d31cfe0df87d54ac84a914b4fb2abeac40fe
opt0 media               9bcfe3eb8c5561a6b45075f88ac1361b90c9d3be6bffeadd46532d43ccca15df
opt0 optical             a25255343f98e716db939a08b0446c0d2ef924b766f71b5df1d7f8ff0dc4adc9
opt0 preflight           1cacd6da1323ea2194383570a7a79034515185263ba781c83e1a31581cbf841b
opt0 deployment.iso      c6856d0b84a3fa08286274ba95978c4e98c70921b483fe32706150f5c85e8e91
opt0 medium.img          7375eb47632c84cb5278637983c9600cbd240135cc82dba951942ce5637522fb
opt0 kernel.sealed       c0e39c57ad07a68cdd40df829294fc630c1aa9740c5aa63ebff8f30fa6b9e0e8
opt1 options             045ac24a7ccc9a9a31f9061f266f482303d120a169c58ab35584e409a5070b57
opt1 base                0ba68ef76896c700c4b7efe9bd19190f21dd7ad829df0e5b82d539c94e5f8903
opt1 media               172fc80c9239633697f18d4ebe60c7388d3b807e5327e1ba9e91edcd42ee19e3
opt1 optical             4b91c726c62df628c09dbbd61489d62717a8d976620f6cc7af7ddf9f2609318b
opt1 preflight           2ea1acedee338314319d4376b0e4a329455faa7a799a0719cf01b6c8c3a9038e
opt1 deployment.iso      b8da4f4cf9f2b76d482d457fc1b1401dbfb444f1570602e9cecbdac249f1727f
opt1 medium.img          c0c3be4376fe6c87c40fcb93a707f64433ee6dfb33cf9053b271e8454f78931d
opt1 kernel.sealed       b15f9dbbb0233ba2500592b4d94ec3ec2fa3eaec243725664a858746acbb407a
replay                   2518b9c4fcbf44a741b94cdeb536e58c580cf989534b228fef1ca8077da8f78b
host                     e933d295e51e5f5f186a710476990119bfe4325b761bad63a61e0d50594eba11
target                   9d2b97383b700a1e36f7d4fd397cb56151bcba04f48bdc36bc29206dfd21fa6c
marker                   1013b87f736804e443dc8304056a6e86de367077002193a268ae01c9dead7e92
paired-build             1c49f7e690e2fd0aa5ce95dbac0b8f4905d925797939c66b73fd458ca8db76e1
host per-stream          36edba550ea149015374bd05362d5b511d28a5cc4b3068564da461d7f492bff4
media tool               d9cf61a819813efacd2639f732ed553af1cf8fa8f78e3df923934e744a00a844
guest runner             26aeeafe7953ea0f9de65a7db346e380b961fe2e734cfd5d346c8a34ef8251c2
```

前置失败（均非来宾）：本轮生成的宿主夹具误留换行转义，修正后全量重跑。此前原型曾遇到宏展开、驱动宏冲突、GPT 测试数据长度、COFF 源文件名差异及独立配对编译参数缺失；保留失败和修正后日志摘要，不计入上述覆盖。

```text
host draft FAIL          20c831412c4f8d128691681a67cc812d5cef1c6e68834c616e7ebbb32f94add5
prior matrix             bce586237a86c5469becdcea2a957d1bcb75a604c251d150862ae8fa24387ad7
prior host-attempt-1     c267a3c4e9812a5678df7ef35bf07dd777c4c2106b7f95da3a3408a40201061d
prior host-attempt-2     66ff919cc80b52dc95a9dedacb4f1ce41281c387e2cf7a1c96ba759f91c065f4
prior coff-attempt-1     f61645c96b75dd3a18599c20ef0071a4ea488e4594bcfda2c55664b78cbb223e
prior coff-attempt-2     cce276ff5e56b494b5ddb3dadae4e086625e0de86047dc09d26a2d3ef4dc842b
prior host-prescope      6f6f2947cf610542117a6793296e7cc15e13db385791d79fa7f2d362cc1ee176
prior host               ef72115f386446a9bc6ff030c10b20afaf5c2df26183abfdbb90843edcfdb55a
prior coff               2710025c2865319227ff2b5f419417fa728cb0ee7e0be8ee4d652a84f39a613d
```
