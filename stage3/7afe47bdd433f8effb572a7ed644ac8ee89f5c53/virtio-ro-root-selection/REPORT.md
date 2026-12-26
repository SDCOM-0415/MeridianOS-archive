# S3-BLK 受控传统 Virtio 只读资料盘：宿主与构建证据

2026-12-26 UTC · 主仓 `7afe47bdd433f8effb572a7ed644ac8ee89f5c53` · 实测与已发布源码树一致，tree `b2e810d289e14f26efed7d6b7c86660912464aff` · 基线 `e35527fc436ad25f66ebf30d877787b97ae81f3f`。

仅验证标准只读协商、受限读取和既有行为对照。不是根卷挂载、系统服务启动、通用只读文件系统、硬件 DMA 隔离或阶段验收。此记录不含 QEMU、实机或截图；固件另验。

## 边界与依据

[OASIS Virtio 1.3](https://docs.oasis-open.org/virtio/virtio/v1.3/virtio-v1.3.html) §2.2.3、§4.1.4.10、§5.2.3、§5.2.5、§5.2.6.1。沿用传统 PCI I/O、单同步队列和既有 512 字节寻址。只接受原资料盘范围（64 MiB 至 64 GiB）的 RO；只协商第 5 位，即使也有第 9 位。报告 RO=yes、FLUSH=no。非只读盘仍按原 FLUSH 策略处理，不把缺少 FLUSH 推断成只读。未新增公共 ABI；不扩展 AHCI、modern-only、4Kn、热插拔或真盘支持。

- 清单为只读，普通设备身份与容量仍可复核。只读盘不自动读标记，不成为设置、测试、安装、升级、管理写入或 DATA 挂载目标。
- 只读盘只给数据缓冲分配 FROM_DEVICE 方向；控制环仍双向。写入/刷盘请求在碰触端口、映射、描述符与通知前拒绝；检查拒绝后队列未变、后续读仍成功。部署专用构建仍拒绝**所有**介质的非读请求。
- 体积调整只让 `os_disk_list_v1` 保留为独立函数，复用启动清单复制循环；未修改比较函数、门限或默认功能。

## 验证方法

隔离 x86-64 Linux 容器，无虚拟机加速。工具固定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，沿用 Makefile 逐文件复核的缓存；Clang/LLD 19.1.7、GCC 14.2、Rust 1.85.1、NASM 2.16.03、xorriso 1.5.6。下列每档使用独立空构建目录：

```sh
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [配置] all check iso usb
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-tool installed-root-base
ASAN_OPTIONS=detect_leaks=0 bash check.sh <只读夹具目录>
bash configs.sh
bash selection_media.sh <只读夹具目录> <新输出目录>
```

以上辅助脚本属于独立审查夹具，不随此文本记录分发。每档 `check` 为五个原生宿主单测及 23 个 Python 用例；其中固件行是脚本模拟，不是启动。用独立生成的离线测试卷（只读普通文件，非设备；独立计划指定 ID），只在内存模型中测试可写操作。替代 PCI、PIO、页分配器、时间与调度上下文；保留驱动实现、Rust DMA 账本、GPT、分区访问器、ext4 和部署选择器。GCC 存储模型启用 ASan+UBSan，模块适配层仅 UBSan；Clang -Oz；Rust -C panic=abort -C opt-level=2。未验证泄漏。

## 结果

- 宿主每编译器普通、Live 各 14 个场景，部署 13 个，共 82/82。覆盖只读容量上下限、RO 或 RO+FLUSH、标准受管 MBR、2 MiB 只读测试盘仍拒绝、正常/倒序的 4 盘混合、可写空盘及无 FLUSH 对照。对只读端口操作数、映射、整个控制环、通知次数作拒写前后核对。
- 双编译器部署模型 A（仅根）、B（同盘 HOME）、分盘、逆序分别为 64、89、159、159 次读（含额外驱动检查），均 0 写、0 刷盘。4 盘混合在普通/Live 档各自只对两个可写内存盘各写 1、刷 1；部署档为 0、0。14 个原有 2 MiB 及非只读对照的 Clang 输出与未修改基线逐字节一致。
- Clang 交叉语法检查 40/40：普通与 Live 各 16 组（工具与 ext4 同开关、AHCI、FAT32、安装器各 0/1），部署档固定工具和 ext4 开，另 8 组。
- 部署工具 `pack/check/seal/verify`、独立 `installed-root-iso` 及 BIOS/UEFI 两个 El Torito 载荷回读通过；仅证明封装与布局。夹具不是系统盘，未装入系统文件。原始输入前后 SHA-256 一致。

## 重基与可复核输出

补丁 SHA-256 `9b38b4ff6ec77836aa797a48d24ef4cf8991f06fcffcf301f4ef03593ba63dd8`。原基线 `05aee8133c42ec1aec9211bf70a13f84089ee031` 对应候选树 `2a25590c44f13226ee4f5d3b2cc7991ddb399a80`，重基后同一补丁无冲突；82 个宿主场景及 40 组语法复验日志逐字节相同。另用未修改的前一基线交叉核对既有读写行为。重基前后实际 `cmp`：早期镜像相同，普通/Live PE、部署模板、封装凭据及普通/部署光盘均不同，后续使用新构建。

配置符号：D 默认；P = `PROCESS_TASKS=1 NATIVE_CONTEXT=1`；S = P + `SERVICE_TASKS=1`；C = `RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1`；I = `DISK_INFO=1 VIRTIO_STATE_DIAG=1`；N = P + `NATIVE_GATE=1`；T = N + `NATIVE_CLOCK_DIAG=1`。每行均为 `BUILD_PASS`，单位 B。

|树|配置|普通 PE|Live PE|距 1,031,680|全量构建日志 SHA-256|
|---|---|---:|---:|---:|---|
|重基前|D|476,160|1,018,368|13,312|`44b6dc0bd883f015c35217138db15d2c852fbeb4ed105485a14950cc4c11f929`|
|重基前|S|482,816|1,030,656|1,024|`c280d146167e11d01a4cbb077df1ff2f9e3c6d37456ea0a88ae531787d607128`|
|重基前|C|482,304|1,030,144|1,536|`79d504aa92361280a768d88f76a0b97d44cef7cdf2e8a1f10e14c9589ad70634`|
|重基前|I|477,696|1,024,000|7,680|`39e2aae373f146f3d97b03798a37855752148165579e75586cf8f0ce9f882676`|
|重基后|D|476,160|1,018,368|13,312|`46028df905db6d5ca367e6b3d895766de451cd45a97862dc764a5ab443afcaf9`|
|重基后|S|482,816|1,030,656|1,024|`2874bf7fe96cac7a1db615a8fa3546dbe109189d84e32fb2bbcd772e11202ddc`|
|重基后|C|482,304|1,030,144|1,536|`a2817a7874ff46dc219cfd725cad4bc83048c8989827c25d96c67c41203b1812`|
|重基后|I|477,696|1,024,000|7,680|`322e67a6dc6a747cb6e014245f0e2c21c7ec6601233b39fdc8463de1c4c1b755`|
|重基后|N|481,792|1,029,120|2,560|`78341dba614e272bd2d00fe3123bcd42c75e683246169557db616c1cfc498f39`|
|重基后|T|482,304|1,030,144|1,536|`7a45caabfc4320fd1dbd3ad26d5f23bf58dcc23b3dab42f277e3d3a710e08480`|

**新基线实际产物 SHA-256**（只记录摘要，不发布镜像）：

```text
f5449c3cbfcd41c91627abbe7f7d43a3d6637b3d3197cb9449c04db2d450a9a3  默认 MeridianOS-x86_64.iso
4012236f8c3396f54f35841e99fab4129ff405a1a8752389eb70172c6d3d59ea  A.iso
9747099e59ba4a6882c3d3cf27b269b6c24578200bb4c3c8ad6ec30856520631  B.iso
51f9515f1697d94d1a01b4978546049c6ad8e8b06fcc4b711f07bbf3c1340c8d  默认 kernel.base
0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32  默认 early.img
aa48caa4c20a73d45048fdc08164b0c182fcb887dfbb51ced1398487c870f837  A.raw
9326d6e2ed2a06a80c64cd7abba90559ae4edc928056b426fbde88e21ff47672  B.raw
a0877034375215009696a09ce09e287314f631f7a3a791b018520c760a7e1014  H.raw
39819bfa2ae6678ee5c2c000123a1d99d6171b3dce070f84664d842292c64ce1  诊断 MeridianOS-x86_64.iso
```

宿主关键段：

```text
selection=A ROOT#1 HOME#0 (NOT mounted) PASS A disks=1 queues=1 read=64 write=0 flush=0
selection=B ROOT#1 HOME#1 (NOT mounted) PASS B disks=1 queues=1 read=89 write=0 flush=0
selection=split ROOT#1 HOME#2 (NOT mounted) PASS split disks=2 queues=2 read=159 write=0 flush=0
selection=reverse ROOT#2 HOME#1 (NOT mounted) PASS reverse disks=2 queues=2 read=159 write=0 flush=0
PASS mixed disks=4 queues=4 read=64 write=2 flush=2    (普通/Live，写入仅限内存可写对照)
PASS mixed disks=4 queues=4 read=44 write=0 flush=0    (部署)
El Torito boot img : 1 BIOS y none
El Torito boot img : 2 UEFI y none
A.raw: OK / B.raw: OK / H.raw: OK
```

## 初版失败与处理

- 进程组合初稿（树 `948795e4f33aa1179fd19d37dede517adcf39db4`）Live 1,032,192 B，超 512 B，`PE exceeds the BIOS payload limit`。不内联通用字节比较的实验稿（树 `b8ccdebd284bd93e3d9c3a64b5875a3c2c510ee3`）的只读数据段增大，Live 反而增至 1,061,376 B，同样拒绝。两次均未生成可验收镜像；最终撤销该比较实验，改为只复用清单复制。
- 初次 GCC 模型编译 `list may be used uninitialized`，显式清零 PARTUUID 本地暂存清单后解决。环境无法运行 LeakSanitizer，未将失败计为通过；仅关闭泄漏检查后，模块全局表保留非本测所需符号，部署链接失败。将模块适配器单独以 UBSan 编译，驱动继续保留 ASan+UBSan，随后全套通过。

## 其余全量日志 SHA-256

```text
2cd1e06f1b961fbaea47043a9fe44074b52f982975bbe2808a5afead0c2bbfaa  初稿体积失败
ded700f2545510b6c9013982bf4d8c5f840e138346c7c221cdda48fe58283294  比较实验体积失败
2f39e8ec3374c84d4d2f5e1eb59778ed1fb324c8a8dfac3243d214e4a1dc25ce  初次 GCC 警告
5d01fc5cbd8f51b39ea1b97bc22120185c2088ce8d65cf1fa05b0411adfc2bd2  LeakSanitizer 环境失败
4ea2f200e060657d690166628ea38917a05127ad5ec1dd04fb91180470aaf586  部署模块适配链接失败
c9e9177694f5cddecf414cf481be8622cda27fb950b5146628f6fbeca500bb2f  混合盘扩充前 70 场景通过
d8f7681dfb10518957f50f3fdb2d4e1c23fb0390d2c2488f9db862cb5da5eaff  未修改基线 14 个对照通过
22976ebcbfbd5dd41d08acae55b22fdac1732e7de3b9f094a281cfb6fbdb1da7  重基前/后 82 场景通过
7c6a110cbe015f6d6129665fbd421f1f715ad49b01b662c3d60e7c5681a919a6  重基前/后 40 语法组合通过
1c1d958a5929818886a32fd48f03bcb533cfa17f0c2d22df5ba62a38f9329383  重基前部署模板通过
90613be6ce494ba5da658f921b87f88cdd84067293dbadb1c12248e4c1a9f540  重基前双光盘回读通过
6913d2c3389f1d337923523f9c08df5520c2ed8f1e98b0d077550ed6fc3db489  重基后部署模板通过
18ea6b831e5964211d3e607cd356e22095d103bed1900b6cc8c9b5888b0e5d1f  重基后双光盘回读通过
f31120940d6886b17f2e1f6daa8ccf5c1f49672aa5b388f98482cb5fce03a129  重基前后产物比较及摘要复核

独立宿主夹具版本
657ecb2d67931e4b4de358fbc14b0c379489de68624e061665cbd1dc064463ea  check.sh
a8ad02f29cf5b6311c347495813a0687ab53da1ce9cd55b7fc8cb7b60a0d101e  model.c
8c065cc42f15b4880560b1d07945bee8a2161327aa384b140a1d2920a422605d  configs.sh
382f05ce1ced08e18089c659ff6264b64a4fd02a5a570ee6cc4fe414cae3287d  selection_media.sh
fd991c074f70bce9b15907dc1d2eaee42b6d724ea8df1439a0a54cbaa788b5e8  fixtures.sh
a704c329b122aea0a6910120c5c3c383ac20a485df8f5d47142cd1ec29f02cfc  base-controls.sh
```

## 实际部署选卷：A/B × SeaBIOS/OVMF

精确树 b2e810d289e14f26efed7d6b7c86660912464aff；2026-12-26 UTC，在隔离容器按告知窗口逐台启动 QEMU q35 单核 TCG、无网络。独立封装的只读 ISO 配对应单个临时普通文件 GPT/ext4 盘，传统 Virtio 协商 RO，QMP 独立核验两个后端均只读、ISO 和盘退出后摘要不变。没有连接物理存储。
四次均读到 HOME 布局，核对独立卷标识；A 输出 root IDs matched; manifest unverified，B 输出 root and HOME IDs matched; manifest unverified；都在 root not bound; stopped 停住。用 QMP quit 结束，非来宾关机。没有发布 VFS 根、校验系统文件或启动 root 服务。
数据盘所有读取计数为正；所有数据盘和 ISO 的写字节、写操作和 flush 都为零。全量编排日志 SHA256：f097ea9d178a86c9f7831d98de5a5e94f1091916765b4fbec7415a1539034d86

### HOME A / bios

窗口 2026-12-26T13:09:47.859730+00:00 → 2026-12-26T13:09:49.681786+00:00；ISO SHA256 4012236f8c3396f54f35841e99fab4129ff405a1a8752389eb70172c6d3d59ea；数据盘 SHA256 aa48caa4c20a73d45048fdc08164b0c182fcb887dfbb51ced1398487c870f837；PNG SHA256 daed4697a3f08c08c1b7272ca26a0e1be97005e7dcb444c1d5c3f29f17524874（不公开）。
光驱统计：{'rd_bytes': 512000, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}；数据盘统计：{'rd_bytes': 200192, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}。
- serial.log SHA256: a9d037d9f84e4877751cf5400f07b59cd5f3ecdba28dcea7e6f60b8a4284441f
- kernel.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
- qmp.log SHA256: 2ca9057829b20a28cda7c9fd232b25be9cbbb450cdfb8c50e71eb2022a151a6d
- stderr.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

```text
BIOS: long mode handoff complete
INSTALLED: record read; HOME A
DMA v1: vd0 coherent direct queue; no IOMMU isolation
INSTALLED: root IDs matched; manifest unverified
INSTALLED: root not bound; stopped
```

### HOME A / uefi

窗口 2026-12-26T13:09:49.683369+00:00 → 2026-12-26T13:10:01.722926+00:00；ISO SHA256 4012236f8c3396f54f35841e99fab4129ff405a1a8752389eb70172c6d3d59ea；数据盘 SHA256 aa48caa4c20a73d45048fdc08164b0c182fcb887dfbb51ced1398487c870f837；PNG SHA256 e21b8bfd21cd93ca413974f30c340b6de7a48c0ef734afce446e8a55c08c8930（不公开）。
光驱统计：{'rd_bytes': 641024, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}；数据盘统计：{'rd_bytes': 200192, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}。
- serial.log SHA256: 6a648e0ae77e6ab38757f50467f3b8e51aa1bdbe0f9cde1218fc010bba042633
- kernel.log SHA256: b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a
- qmp.log SHA256: d2b17cb072c78b7d277391e0e8d1782381d509644ff8e855f89cd8154bf0aac2
- stderr.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

```text
UEFI: ExitBootServices complete
INSTALLED: record read; HOME A
DMA v1: vd0 coherent direct queue; no IOMMU isolation
INSTALLED: root IDs matched; manifest unverified
INSTALLED: root not bound; stopped
```

### HOME B / bios

窗口 2026-12-26T13:10:01.724299+00:00 → 2026-12-26T13:10:04.122812+00:00；ISO SHA256 9747099e59ba4a6882c3d3cf27b269b6c24578200bb4c3c8ad6ec30856520631；数据盘 SHA256 9326d6e2ed2a06a80c64cd7abba90559ae4edc928056b426fbde88e21ff47672；PNG SHA256 bde2957b0e7783543a39e6892d54339c2b2cb7e31a6107d6826f392ca4d50e58（不公开）。
光驱统计：{'rd_bytes': 512000, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}；数据盘统计：{'rd_bytes': 339968, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}。
- serial.log SHA256: c176bd2d644dd68b37b6fa67691f07201e35944900c2365d72912587ab0ba429
- kernel.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
- qmp.log SHA256: 1ad5ba22145ffb1007d854e3eae82389ae557db72c1079c14b896235363610d2
- stderr.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

```text
BIOS: long mode handoff complete
INSTALLED: record read; HOME B
DMA v1: vd0 coherent direct queue; no IOMMU isolation
INSTALLED: root and HOME IDs matched; manifest unverified
INSTALLED: root not bound; stopped
```

### HOME B / uefi

窗口 2026-12-26T13:10:04.126601+00:00 → 2026-12-26T13:10:17.334334+00:00；ISO SHA256 9747099e59ba4a6882c3d3cf27b269b6c24578200bb4c3c8ad6ec30856520631；数据盘 SHA256 9326d6e2ed2a06a80c64cd7abba90559ae4edc928056b426fbde88e21ff47672；PNG SHA256 0f30885905fe87e754e2cc4737f7aa88bf74f7a00e29e55a37b82a696c173e7b（不公开）。
光驱统计：{'rd_bytes': 641024, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}；数据盘统计：{'rd_bytes': 339968, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}。
- serial.log SHA256: db691922d81ff1a1568df937dc21396c2e60c6489e1aecf69d1c2308a7d80167
- kernel.log SHA256: b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a
- qmp.log SHA256: 6f99b7ad895b845320e3b5e57ed1c02f0e21f378ed35bb86dc5cd908291dd284
- stderr.log SHA256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

```text
UEFI: ExitBootServices complete
INSTALLED: record read; HOME B
DMA v1: vd0 coherent direct queue; no IOMMU isolation
INSTALLED: root and HOME IDs matched; manifest unverified
INSTALLED: root not bound; stopped
```
