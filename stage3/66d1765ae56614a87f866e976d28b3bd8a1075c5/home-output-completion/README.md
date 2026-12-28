# 3A / HOME：同一笔输出事务的变更详情

2026-12-28，主仓 `66d1765ae56614a87f866e976d28b3bd8a1075c5`。基线 `a7f4ece4588abb7fb7f84312c8a64924481b72e3`；受测候选树 `f1d098d2f0a97da8b693e1deee94809f8260e3cd`。最初从 `9f74591277ba6cf397e518bde4db98b1065a0b5a` 准备，快进后核对 ext4、HOME、分区、部署记录等受测源码没有上游差异。私有临时索引应用补丁得到上述树，逆向应用回到基线树 `fac2f8b4841242feac573161951dd948ace4999b`。

## 范围

- Linux 6.18.64 x86_64 隔离容器，rustc 1.85.1 (4eb161250 2025-03-15)，无加速器。只在宿主执行 Rust `output::stage`、`write`、`finish` 和 `finish_detailed`，使用纯内存稀疏页、固定 HOME 目录与测试用 `Service`。没有文件盘、块设备或实际刷盘。未启动 QEMU，未运行目标程序；无截图。
- 脱离部署入口的 rlib：x86_64 Linux / UEFI 各 opt-level=2、z，四组均以 `-Dwarnings` 编译 create-only、output-only，以及有目录槽的单盘/双盘 × 原生/回调提供方。仅构建及源码核对提供方，未模拟登录或执行其账本、卷复验；没有验证来宾、跨重启持久化、故障恢复、通知或生产写入。
- `output/disk.rs` 沿用原锁内预案及最终复读，创建由 `home/path.rs` 核对初始版本，覆盖和追加核对同 inode、代次、版本、时间、块与全文。只有成功收尾才构造详情。提供方经 `home_provider.rs:259` 的 `port.confirmed` 后返回；`home_callbacks.rs:406` 仍只取旧接口的成功与否。C 接口、MHO1、SavedPin、权限、默认入口及路线图不变。

## 复现

在主仓对应检出中，指定本批存档测试目录（含 `verify.sh`、`compile.sh`、`compare.sh`、`image.rs`、`check.rs`），Git 对象库须有基线。用工程工具链运行 `bash "$TEST_DIR/verify.sh"`。此复现入口组合本次分步执行的基线库、`bash compile.sh <输出目录> <2|z> <目标>` 和 `bash compare.sh <输出根目录> <2|z>`。所有构建输出在临时目录，测试不用镜像，不改检出。

## 结论

六次独立运行（两个优化级别 × 基线旧接口、候选旧接口、候选详情接口）每次同一组 1,041 例。数量是复跑，非 6,246 个不同场景。

- 9 例成功：`>`/`>>` 对应模式均可新建；已有文件追加、等长替换、截短、内容不变的覆盖、较长替换、追加到 4096 字节、合成 64 位版本进位。核对原/终长度、最终内容、零尾、标识和日志序号。版本进位只测试本地读回整数，不作跨启动序号判断。
- 1,032 例没有回执：两种模式 × 目标存在/缺失，逐次中断 862 个读取、92 个写入和 32 个屏障，4 次最终数据读回不符，40 例分阶段撤销、放弃、丢弃、空输出、空写、单次/总长越界、时间不合法，以及 2 例已存在目标版本变化。未写入前失败要求拒绝或正常放弃；写入后失去确认要求 `Unconfirmed`，不推断回滚。
- 新建每次 237 读、29 写、8 屏障；修改 194 读、17 写、8 屏障，均为夹具调用计数。逐例将授权/读/写/屏障顺序、页号、完整写入字节、最终内存页和旧结果表示流向 `sha256sum`。六次摘要同为 `a3ad99d0ecb8415e97359fd7ab42f6bcc7f16589ffb60632a493db45fff0c9b6`。无额外 I/O，未保存原始页流。

## 试跑及日志

- 首轮小矩阵 525 例通过，后扩展到四种模式/存在性组合。旧版试跑包装脚本误用已有目录作可执行输出（`conflicts with the existing directory`），改为单独名称；扩展越界夹具把覆盖误当追加保留旧前缀，基线触发 `assertion failed: w.write(bytes).is_err()`，改为仅追加保留，再全量重跑。均未因此改动主仓代码。一次临时源码展开参数顺序错误（`Not found in archive`），改用 `tar -xf - -C` 后正常，无测试结论来自失败步骤。
- 关键输出：`PASS identical command order, writes, page states and compact results`；`provider callbacks pair: PASS`；`reverse: PASS`。
- 完整日志只留 SHA-256：

```text
79318e4bb249a4d540422273e1295539bc90c6b65bfc7f9d84ddb8b8544578b5  comp1.log
0b720a650d0cbca03c063d8da4927b9a463a8eb2ddb6a84994e71368972773f2  comp-uefi2.log
3e11585a531eb0e18ee2f5dd8bee76ccee077b3f572eefec80fb01a572a72300  comp-oz.log
9b5f5baf35c9bc686c2655cccb321fac0f74ade67c13b061e508900b42ec7bee  comp-uefiz.log
3efbce2122a0350baafbbd3087912dbcac44a378649e4a97745fca8eeb68515b  smoke.log
b56c3a39d22e0171b51d595c6663ef4e542c04a1b097d724a57acd728cdf6162  compare-driver-first.log
b7720030fc299696e972733d37a200f504252edc23ed97547892db4265dae2c6  compare-prefix-first.log
49ac18e0d2590f747033c1613f6cfbb1e8f50f26ff50816efa17ecab0e1c7259  compare-2.log
34bfbc08011423919aca5fba0acab8e4afd01abfccb8c7536cdda7720c3b2e05  compare-z.log
4d4caad456b7c8c194e535880861249a59ac7572ccbaa7bfe40d7824582c7541  roundtrip.log
```

根代理独立检出并核对了候选 Git 树，再用相同夹具完成 Linux `-O2` 的基线旧接口、候选旧接口、候选详情对照，同样得到三个 `a3ad99d0ecb8415e97359fd7ab42f6bcc7f16589ffb60632a493db45fff0c9b6`。本批不勾选 3A 条目。
