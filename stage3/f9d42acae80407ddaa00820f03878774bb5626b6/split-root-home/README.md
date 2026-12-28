# 3A-4：布局 B 封存 ROOT 与可写 HOME 的分卷接入前置

主仓 `f9d42acae80407ddaa00820f03878774bb5626b6`；试验基线 `f0a45bd78a7b09b1412122314fda98345f8a3bf8`，最终独立树 `5ca84fe4f0ce6273de004a5ae624d7adbbbd1ea9`。2026-12-28 UTC，独立 x86-64 Linux 容器，Debian 13，rustc 1.85.1 (LLVM 19.1.7)。

仅在已有私有 `os_home_pair` 输出回调的独立库增加显式 `os_home_split_root` 档。固定无日志 ROOT 必须由真实配对持有者对照**原已发布的封存**读，不自动重封；原普通 HOME 路径继续独立核对目录、代次和 JBD2，执行原写入、刷盘、读回及隔离。布局 B 下 ROOT 的底层 /home 不得含条目。无默认登记、启动或设备写接线。

## 复现

在加载项目工具链的环境中，令 `$P` 为附件脚本目录、`$SRC` 为候选源码、`$OUT` 为独立空输出目录；需 Linux-x86_64 的宿主与 UEFI 两套 rustc core。

```sh
bash "$P/run.sh" "$SRC" "$OUT"
bash "$P/gpt.sh" "$SRC" "$OUT/gpt"
```

## 结果

- 宿主 O2 实际调用新 `catalogue::split::verify`：空、1、2、62 个直属文件共 4 个接受；488 个拒绝，其中逐读点中断 462 个，另测封存不可读、部分页、代次/卷错配、缺 HOME、附带日志的 ROOT、待提交、错代次/创建标识、额外节点和非法文件形状。只读入口无 write/flush。
- 单独用**现有** `output::stage → write → finish_detailed` 在同种合成页上新建 1 字节，复查成功；ROOT 全部保留页逐页相同、零写，HOME 模拟 29 写请求、8 刷盘回执。该写测试使用独立测试适配器，不运行 MHO1、调度器、进程身份或 Port 回调，也不证明介质真实刷盘。
- GPT 对照从未改的 `verified` 与原解码函数生成单独宿主测试。两份完整 GPT 通过；两次各 67 个读点分别模拟错误和 511/512 短读，共 268 个拒绝。没有驱动调用。
- Linux 与 UEFI：旧双盘/新分卷 O2 各三库（12 份）成功编译；Port 和回调宿主/UEFI 均**只编译**，未运行。最终版本仅裁剪不可用的 reopen 冲突组合，不改成功路径，额外做了类型检查。旧阶段 2/默认启动和五程序完整 ROOT 均未做运行验证。
- 失败记录：初轮手工库命令漏加既有 `mrd_system_manifest_v1`（E0432）；第一版尝试用日志分配器检查无日志 ROOT 时，合成根因保留 inode 8 未当作保留空槽被拒绝，后为新档补正确规则；其后测试辅助检查把 HOME 挂载变更的首次拒绝读取误计为 0 次，实际为尝试一次后拒绝，修正测试后通过。未把失败当成功。
- 只使用自行构造的内存页，没有磁盘、镜像、真实凭据、独立授权、封存部署材料、QEMU、截图或外部第三方代码；只复用同项目 Apache-2.0 源码。未修改任何授权和文件权限语义、未勾路线图。真实排他所有者、原 ROOT 封存借用、安全发布可写 HOME 及同代普通会话均仍待接线。

## 完整日志 SHA-256（仅留摘要）

```text
9e1adc88384616c3edcc8716dc7489add885c8751adae575c8db2a3c737435a3  host-initial-harness.fail
48edd5d2e48a63794f45e7457f4af8f3765aec5481e0ecfdad73c53d477ec959  host-final.pass
c30a89f1a65dc4b8befc5cac5a813b187d5d0a8cc918560d2c0266ce9e82acd9  uefi-rlibs.pass
75a3d2707cf183041f1db9ecbc6fb21f3fab8e2f8df70aca2ec77365bb82cdf4  gpt.pass
0a3f95336bff2936d188c41b7eafb9966e001904cf66029ad864786330d2d730  final-typecheck-linux-uefi.pass
cb0c59e95f1a474652956cd450ea426662b28ef88ff9f21836995dd5f6855abe  split-plus-reopen.expected-rejection
05dfa9663cb1aa40cef215511c9d110a4bbbc86e990abcb52330a2975360f711  ordered-plus-reopen.expected-rejection
```

冲突档检查：原 ordered 与只读 pair/reopen 混编本就会拒绝；在同样不被支持的 flags 上，分卷档额外给出 `sealed ROOT plus writable HOME requires the isolated output library`。未见缺失 `allocation_sealed_root` 或 `catalogue::split`；原冲突档的三个参数诊断在加入分卷选项前后逐项相同，并不影响任何支持的编译档。仅对支持的 Linux/UEFI 分卷档复查最后修订的 metadata。

### 发布树复核

独立候选应用于最新主仓 `66d92efee25df301dacb1575802a88b8e2e8a883`（先前发布的 Shell 变更与本批文件不重叠），发布树 `bed830154f9e9c93657b30cb1a9f22f1a9a7a50d`。根代理独立复验同批 Linux 宿主两档，三库分别编译通过，四个布局接受、488 拒绝，合成页单字节成功，写入计数与原报告一致。原日志 SHA-256：`ef9b2cf985dc26b9db28a20f108e3378415d2d108bf0f4b6eda4f73bbe12698c`。

### 结论节选

```text
x86_64-unknown-linux-gnu existing three libs PASS
x86_64-unknown-linux-gnu split three libs PASS
one-byte ordinary create + clean reopen on inert pages: ROOT write=0 HOME write=29 HOME flush=8
PASS accepted=4 refused=488 ROOT writes=0 HOME writes=0 flush=0 (read-only trait)
```
