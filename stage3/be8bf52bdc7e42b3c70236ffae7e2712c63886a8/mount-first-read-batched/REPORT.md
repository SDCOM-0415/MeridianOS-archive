# 挂载服务首读：已封存 ext4 块复核的提交次数

2026-12-29，主仓提交 `be8bf52bdc7e42b3c70236ffae7e2712c63886a8`，被测树 `36fe5919ad208e625a270da572c63d6e18924b27`；基线 `2f1fc2f988c0cb77b5f9bc6e8341209abcbf2170`。Debian 13 x86-64 隔离容器，Rust 1.85.1、GCC 14.2（O2 + UBSan，错误即停）、Clang 19.1.7（Oz）、e2fsprogs 1.47.2。**宿主测试，无硬件加速或来宾画面。** 不是实际 BIND、READ、READY、服务启动、登录或 VMware 验收；没有签发、封装或安装部署介质。不能据此断定首读超时已消失。

## 结果

使用带保护 MBR 和双份 GPT 的不可引导普通文件；A 为一块虚拟盘上的 ROOT，B 为同一块虚拟盘上的 ROOT 和独立 HOME 分区。各分区 64 MiB，ext4 4 KiB 块、4096 个 inode；ROOT 有空的 /home 和 /root，HOME 只有空卷根。e2fsck -fn 通过。宿主从分配位图按序取得 263、261 个块，并通过与读端相同的逐块摘要接口构造测试输入。没有部署程序、凭据或服务任务。另以 PREPARE 走到真实 pin 后验证因缺系统树而拒绝。

实跑 Mounted::check_storage → sample、选择器、模块依赖与引用、原分区访问器、GPT 两副本解析、挂载点复核、原 BearSSL 摘要、virtio_blk.c 的 request、队列描述符与完成检查；外部 PCI/端口、DMA、设备、时钟和调度上下文为宿主模型。计数为**一次完整 sample 的队列通知**，不是计时。测试表为可停的独立存储和 ext4 模块，持有引用和依赖时停用分别被拒，归还后清除引用。未发布 VFS 或模拟授权。

| 布局 | 原逐块 / 缺回调 | 合并后 | 读扇区数 | 完整 GPT 扫描 | 写 / flush |
| --- | ---: | ---: | ---: | ---: | ---: |
| A | 349 | 119 | 3089 | 11 | 0 / 0 |
| B | 681 | 223 | 5988 | 20 | 0 / 0 |

- 两个 C 编译器分别联测 Rust 登录文件开、关两种读端。每个组合、布局和表形态重复 4 次，共 96 次有效采样。短表（尾部放拒绝哨兵）、完整表空回调、完整表批读三者逐扇区地址及顺序相同，重复测试逐次比较。A 地址流 SHA-256：`cd717cb20db50b96bda070eec7b37b59f9995fb43a976595042d8a896dbf733c`，B：`423a26b598cb4809f516dac06a3b202382909e5263fdd8f4ad9d317f7e244642`。
- 每个组合的 A、B 各 15 例失效，合计 120/120 拒绝：短完成、状态错误、设备变化、DMA 解映射失败、访问后 GPT 与最终清单改变、尾块改变、首批 8 个位置分别改变。驱动另拒绝 17 种越界或设备条件，末端正好 8 块及末块 1 块均可读。
- 只在 RECHECK 的锚点复核后使用批读；PREPARE、CONFIRM、FILE、DIRECTORY、PROGRAMS 和启用的 LOGIN_FILES 均无批读。空回调、0 字节、过短、过长、空指针以及 6 种畸形表拒绝；7 种序列覆盖孤块、间隙、末块、连续或交错至 512 块。只比较实际读取边界，不把合成的块号列表当成可发布的卷。
- 两编译器各 4 个 FIRST/endpoint 组合与 4 个独立双盘观察组合通过编译检查；各 4 个双盘观察与 FIRST 混编均按预期拒绝。部署首任务未封签内核 658432 B，SHA-256 `e0e24323e730501285be9dace964ff8feeef0a218d83eedb9ad7baddc481e5da`；映射表有 os_disk_visit_runs_v1 与 os_ext4_mount_visit_runs_v1。
- 默认档普通 PE 479232 B、Live PE 1024512 B。原始文件**并非逐字节相同**：普通 PE 变化 8 字节均来自 CodeView PDB ID；Live 变化 20 字节为内外两份 PDB ID 和内嵌 PE 的原始 cksum。核对全部差异，无其他字节变化，两个 .text 均不变；MBR、Live stage2、B/C 槽和 early.img 均逐字节相同。未生成 ISO。

## 复跑

在两个主仓版本分别构建默认目标 `make -j4 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 build/live/BOOTX64.EFI`。以下在候选源码根执行。T 为存档中的宿主测试目录（绝对路径），W 为新建独占临时目录，BASE 与 CURRENT 为上述两个默认构建的 build 目录。Rust 编译器须能为 x86_64-unknown-linux-gnu、x86_64-unknown-uefi、x86_64-unknown-none 定位目标核心库。所有生成文件留在临时目录或本机构建缓存。

```sh
make -j4 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 INSTALLED_AUTHORITY=1 INSTALLED_MOUNT_TRACE=1 installed-root-programs
python3 "$T/images.py" "$W/images"
bash "$T/check.sh" "$W/suite" "$W/images"
bash "$T/matrix.sh" "$W/rejection.log"
python3 "$T/closed.py" "$BASE" "$CURRENT"
```

宿主脚本只在临时副本末尾添加测试访问点，不修改主仓源码。不把普通文件的测试记录当作部署批准、硬件或服务身份。样本没有真实账户或密码，不涉及终端输入。

## 失败与修正

1. 环境初检没有 mke2fs，改用经 Debian 签名索引校验、仅解至临时目录的 e2fsprogs 及依赖。第一次直接比较普通 PE 在第 449853 字节不同；保留实际差异结论，后续按 PE 调试目录和内嵌 payload 的校验逐字节复查。
2. 首轮补充 PROGRAMS 断言失败：`assertion failed: f.single > 0`。样本的 manifest.bytes=1 在系统读取前即被正确拒绝。改成规范长度 1680、仍不提供系统树，确认实际进入单块捕获后拒绝，批读次数为零。未因此改产品策略。
3. 首次双盘组合误用了默认安装器开关，触发 `pair review requires its own read-only installed entry and legacy Virtio driver`。明确用独立观察档的 OS_SHELL_INSTALLER=0 后复跑；仍拒绝与 FIRST 混用。

全量日志只留以下 SHA-256 与上述结论：

- 初检缺 mke2fs：`48e3c18e8e4a0a79827681de6133ba46490516d8c71ed2b39798c559764a573a`
- 临时依赖就绪：`ff1340572bc9f6a03966dee9d721645b21348a05be18f3e501291b985dafd691`
- 两卷 e2fsck 通过：`7108a7c7a851b11ed4877a1d3081d5542c0ad6fee46b0fcd4f70a1771f8b9c85`
- 早期候选编译通过：`1a1dd67353ab6ab546edaeff8f7d5e1ac61c0a92074469a93b523b5f2cf9ff91`
- 边界调整后候选编译通过：`0dd461cffd431f139f5fae64dcaf2d2c84632efb0b193500ac1188d1a02ee2a9`
- 最终部署首任务编译通过：`5090512865bafa4cfbec983c965816bd2cd71ec731626911d93130caea3b35d2`
- 初轮 GCC 计数通过：`18b3d26103f2fbe53a1d43a768d841df971b0f9e1e7303cdb1bf81f4efe5639b`
- PROGRAMS 输入断言失败：`e40eadc644f9f263ccf28f68136b2e79eb252e647f3576f5923711639f9d3eeb`
- 最终双编译器 × 双读端通过：`198def9a3bbdc92a6600f7479aebad2925b456e8070909066ce73beb360869da`
- 双盘默认安装器不符，拒绝：`8ed00a431d787639ea7f289d38834c45413b793dc9f9a69757cc0ba9d26272df`
- 组合正反向检查通过：`e6b01d8cef78b827cc02b7608944218b2f6a088aea0749f42b1ffbfdfab21c83`
- 默认基线编译通过：`0fef22a45a42f45d7d5b7548063fedc21a49c6662526664bb6e7c7a7afaedd5b`
- 默认候选编译通过：`8eeacdf4a8118ea4909acfef9bc1e51b210f725015ea7af3d1e29b3b6327349b`
- 普通 PE 原始 cmp 不同：`fdd4c143b10a615e8c92e503df70aa9a6b62d841c2544e874442324803b08b91`
- 差异范围复查通过：`f09091e32f0d009f0795fe6f3ab4c09f8ee69cac65db5a4517cbfd6dbd20ba7b`
