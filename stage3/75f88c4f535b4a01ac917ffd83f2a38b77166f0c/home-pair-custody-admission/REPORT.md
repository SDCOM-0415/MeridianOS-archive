# 3A-3 子项：双源预案与双盘队列的一次性准入

2026-12-27，Linux x86-64 容器，**仅宿主测试及 COFF 试链**。主仓提交 `75f88c4f535b4a01ac917ffd83f2a38b77166f0c`，合并基线 `3072c0fbf5af91390b1cd162300d8d7c9f8cf9d8`，实测树 `22f22686caf3574834e8059f24877e575529ec0c`。此前从 `92c3b77dfdeae7ce83eab71e20d504bdaf790f09` 重放的树为 `41c7325df415e5264a475372f6664fcb79ddc834`。两基线间只改四个原生进程诊断相关文件，与本批八个路径没有交叉。两次检出使用同一补丁，SHA-256 `27fe815906e563b1ebb54a19603c3e2928c089a6a8e5b67e52c1c7fc2115a88e`，无主仓测试夹具、构建脚本或授权实现。未改公开 ABI、默认构建目标和路线图。

**结论：受控宿主模型通过；真实双盘排他与来宾启动待验证。** 默认关闭的固定双源与当次队列关联仅供只读复核。此档不能挂载、启动服务、登录、写盘或刷盘。没有部署审批源及能实际阻止别名、热换和外部写入的独立设备所有者，不得将测试模型接入来宾。没有执行 QEMU、真机、全量 smoke、掉电、冷启动或截图；测试没有可截图的来宾界面。

## 方法与命令

- GCC 14.2.0 `-O2 -fsanitize=undefined -fno-sanitize-recover=all` 与 Clang 19.1.7 `-Oz` 各一档，C17，Rust 1.85.1、2021、`-Dwarnings -Cpanic=abort -Copt-level=2 -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1`，宿主及 x86_64-unknown-uefi。平台 COFF 使用 Clang x86_64-pc-win32-coff、lld-link；Makefile 固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的 11 个文件全部按 SHA-256 校验。仅离线使用已核验缓存。
- 独立临时验收脚本：`bash replay "$MAIN" "$EMPTY"`、`bash edges "$EMPTY"`、`bash coff-check "$EMPTY" "$TOOLS"`，分别重放主矩阵、上下文/代次、无来源试链。MAIN 含对应基线的主仓，EMPTY 为新建空目录，TOOLS 是本地已验证工具目录。脚本不在主仓和本报告中；下列是测试步骤、边界和断言，不是已发布的 make 测试目标。
- 每次均在全新目录按指定 SHA 检出，`git apply --index --check`、`git apply --index`、`git diff --cached --check`、`git write-tree`，再用独立索引重放；检查 `docs/home-pair.md` 的 43 个本地链接。按文档的只读外源档增加 `-DOS_INSTALLED_PAIR_ADMISSION=1`、`meridian_provider --cfg os_home_pair_admission` 和 `pair.rs --cfg os_pair_sources --cfg os_pair_admission`。单独构建不接两外源的拒绝档。锁定账户扩展仅同编测试，未接入本批行为矩阵。
- 使用 Python 3 生成驻留记录、固定的八份合成文件、MRDSYS 和两份 GPT 视图，每盘 131072 × 512 B。e2fsprogs 1.47.2 在匿名 memfd 上 `mke2fs -t ext4 -b 4096 -I 256 -N 256`、`debugfs -w` 制备两组各四个 6144 块卷样本，`e2fsck -fn` 均通过。制备不计入产品路径的零写统计。未访问物理块设备。
- 运行实际已安装入口、私有双源准入及驱动请求、驻留记录、GPT、ext4 与 MRDSYS 读者；模拟平台 HAL、PCI、DMA、启动环境、核准及锁。两个固件字段值、两种盘序和有无 ESP 的八个组合是**宿主参数**。成功只到 `pair MRDSYS checked and retired; no mount or services`，仍停止；无来源时不探盘。

## 结果（每个编译器、每棵树，分组重复用例不累加为独立覆盖）

1. 616 个固定入口场景（8 通过，608 按预期拒绝）及 1287 个逐核准点撤销，共 1903 个。正常一次为 635 次读、1287 次核准、25 次核对标志扇区；全组 450592 读、916348 次核准，拒绝后没有再读，写入与 FLUSH 均为零。包含单侧缺失、两预案不一致、越序领取与重复领取、队列替换、两锁失败、卷或清单变化及末次复核撤销。每个独立检查窗口仍最多 512 请求，635 是多窗口合计。
2. 192 个入口和 80 个直接生命周期场景。8 次陌生 PCI BDF 在复位和 DMA 映射前拒绝。40 次 BDF 正确但容量、epoch、读写角色或 FLUSH 不匹配：控制环已 READY、PFN 已登记、总线主控已开启；零数据映射、数据描述符与队列索引全零、未通知介质，不回收仍可能活动的控制映射。**不等于没有初始化 DMA。**
3. 自身重复预案、启动失败、未领/仅首领/双领就交还、重复确认与发布前撤销均受检。发布后撤销例只读到 367 次，正常为 635 次。显式交还后、撤销启动槽前后均记录 HOME 锁 → SYSTEM 锁 → 所有者，顺序码 768，Owner 仅销毁一次，之后才结束传输准入。顺序验证不证明实际物理排他。
   - 合并树另运行 `bash release-order "$EMPTY"`，每编译器 96 例。40 例在开始释放时准入仍有效，含正常交还、核准或取锁失败、交还中撤销。另 56 例因读窗口失效、队列变更或撤销，**驱动先封死准入**（`RETIRED`，清空路由关联与签出快照），上层随后才按原顺序释放守卫和所有者，结束 Rust 作用域。所有回调均已离开活动 I/O 窗口；只有 SYSTEM 锁时为 68，只取得所有者时为 8。不能把正常退场顺序外推到失败时的传输封锁。
4. 120 个模拟采样场景，8 次零身份和 8 次身份冲突拒绝，104 次固定、可重复采样仍独立核准。RDTSC 与盘序组合仅为本次启动的关联值，不是秘密、签名、授时或跨启动防重放凭据。另 64 个边界场景：准入、双方领取、确认、首个已准入复核处的 40 次服务上下文失效和 16 次队列代次不足均零读；8 次只余最后两个非零代次的正常关联无回绕。
5. 入口、读者、驱动各拒绝 32 种冲突 C 配置。Rust 两目标各拒绝 15 种冲突、2 种缺库、2 种超限大小。另验证驱动缺失独立复核或非法准入值，以及两个 Rust 入口缺少所有者或来源时按预期拒绝。未启用的六个配置组各选适用对象，C O2、Oz 分别 15 份汇编与各自基线相同。两次重放所得无来源双入口 PE 均为 107520 B，SHA-256 `6c883df34870680566954a7498edaef318a204da3f800314ac58c61d7515b571`，与旧无来源模板逐字节一致；旧候选另作过双源模型试链，未执行、未作为部署镜像。

## 关键输出

```text
absent 0 0 0 0 0 0 0 0
checked 635 1287 25 1 1 2 1 1
clang including revocation Counter({'verification': 1567, 'controller': 176, 'enrollment': 48, 'custody': 32, 'admission': 32, 'plans': 16, 'checked': 8, 'layout': 8, 'rejected': 8, 'absent': 8}) Counter({'checks': 916348, 'reads': 450592, 'markers': 18745, 'boot': 1903}) writes=0 flushes=0
gcc bracket 9 2 2 367 367 367 768 1
gcc bracket 10 2 2 635 635 635 768 1
PASS identical disabled -Oz 15
gcc 96 teardown cases Counter({'early-closed-before-release': 56, 'admitted-at-release-start': 40}) full=768 partial=68 owner-only=8 writes=flushes=0
```

早期测试夹具失败也保留摘要：C 初次编译报 `misleading-indentation`；采样夹具早期一轮断言未附原因，另一轮对主动变更身份后的事件 52 仍断言原身份；生命周期夹具初次在直接撤销场景 9 的 `bracket` 断言失败。终版分别核对变更结果及“已撤销读者与仍待交还的传输准入”两层状态，按先前和合并后的固定树独立复验。早期 1879 例矩阵及探索性记录仅作过程证据，不抵替终版结果。

## 全量日志 SHA-256

`dev` 为早期探索，`candidate` 为原候选，`recheck` 与 `merged` 为独立重放（replay 含各构建、测试原始输出及各分项 SHA-256）。仅保留摘要和哈希，不上传模型、镜像或全量日志。

```text
feb546643ca0bff0b569e23e86b4f23cd7e3f34b542764a2801d3d5ee620664f  dev/build-1.log
feb546643ca0bff0b569e23e86b4f23cd7e3f34b542764a2801d3d5ee620664f  dev/build-2.log
8ed49dcfdd0da85c14ec133cb81010df7788091153d024c63e64ad2ea41048da  dev/first-1.log
2a4e472fbb339af16595c70ec934ce9c65b8558dba344f004d7da2983937f8c9  dev/fixtures-1.log
ed61ad61a439cb9629614f44eeaa8c11d436d171f9debd7683b252e44896af7f  dev/host-1.log
66a8a4ff66ec1f9138df3286169b9c835fd2fb22b63b66a21359b8de5a341ad3  dev/host-2.log
66a8a4ff66ec1f9138df3286169b9c835fd2fb22b63b66a21359b8de5a341ad3  dev/host-3.log
f30b09b70521d7485556eac64f658040fc4733763f3758bbfcd5b85e00126555  dev/matrix-1.log
770d576a8e94e32e34780f96aa167d9d998cbd70c9432642695e8fb156e63a10  candidate/check-1.log
a9ac2d01f73684097a907ecfdf15649987af7bc9ba8a734bd5144212a4c92775  candidate/clock-1.log
a823e023a4df2896cdeb68e4524f4b2bb8771f67a57e82282a050471c782de4a  candidate/clock-2.log
3e6ce207a6e24e4167a10aa4a9371b529ff7ba9a0bd152a69c10440bbc4baf2c  candidate/clock-3.log
ce0f6fdb04ab84d78c3fb08d3785d462b0edc2e8698542162fbb7f298212e374  candidate/compat-1.log
96abd9d9429baca8663e7eddd843a86a7d73855fd099eec83ec3e1a6f32cd425  candidate/driver-1.log
d80b09b62541ea3101489107d04c407687135e37aace93c58740aa7ebd2a70bc  candidate/guards-1.log
29e7a65505eba44b586470b754cfc7cb01e59e00f3cd0bdb83885afe423bbc5b  candidate/lifecycle-1.log
45a2da71bb82ed5dd6fe967258864119b8bf26b190c3cb440389ac38072e284a  candidate/lifecycle-2.log
61af4a14f9983adfdf38da776fe73c060968e86c77cf3c84db344e4b7b848167  candidate/matrix-1.log
39cd5c75cfd3d499954467c3c47b95ecb789a88c629e729ef59b4ea419c5278b  candidate/scope-1.log
10c64f43e5de8cecad13eefb6f7df81c50f9a659514b17fb2eebea0df1f12d5b  recheck/coff-1.log
f6e4ccec3d5b2cef441da329c37acc56390d6272bfb343708d3a121cd5d6e6ae  recheck/edges-1.log
9848834d780d93ca7a518d35bc1cc6903424294602788ff71e4a8779573b2b03  recheck/replay.log
d914c41239da897fe3f9c85a2fb6015b3513c238c3bfb2e3a92eb72cfe4e360d  merged/coff-1.log
9f3ded0da2f1aced6dc55668281cfc3bd72c3f92878a8e520b45ece63a10dbb0  merged/edges-1.log
0599c3a8be8b23b832f6d3f3b55d184055471d025940599df420c420f4949661  merged/release-order-1.log
924bcd1c8d4e3baeed98f34700262609339c897881f289b2ae74424588c51c5c  merged/replay.log
```
