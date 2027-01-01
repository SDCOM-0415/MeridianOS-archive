# 根卷第一次 READ：两次 pending 时钟之间的页表核验成本（仅宿主）

- 主仓：`0025c882271fb572fd359b3c1e9b7ad638a290ca`；tree `955705028bd1162867a18e033a256dd461a5b6bc`。时间：2027-01-02 02:58–03:00 CST。
- **范围**：Linux 6.18.64 x86_64 共享容器，单线程，未绑核。rustc 1.85.1、Debian Clang/LLD 19.1.7。没有虚拟化加速、QEMU、固件或画面；不含介质、保管方、挂载、服务启动、READY 或登录验收。
- **结论**：按下列静态组合，23 次核验的两轮宿主线程 CPU 中位耗时为 **59.958 / 64.328 µs**。这只说明宿主热态量级；不能换算为 TCG 或真实首读耗时、断定超时根因或排除任何来宾瓶颈。没有改变超时、权限或核验次数。

## 复现

在含上述提交的主仓本地副本旁执行（第二参数须为尚不存在的临时路径）：

```sh
bash qa/run.sh /path/to/MeridianOS /tmp/new-map-run >map.log 2>&1
sha256sum map.log
```

脚本在新目录展开指定源码，执行 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 native-init native-mountd`。用未经修改的 `early_elf.rs` 和 `user_space.rs`（含真实 `user_tables.rs`）分别编为宿主对象，地址空间对象采用安装档 size 优化、native context/gate/handles/streams、installed init、service tasks，Linux ABI 而非 UEFI ABI。脚本固定校验两 ELF 的 SHA-256：

- init：`c59d7578fdf6024cf86fc0d0ce33cd4ab22508be9ed6eb76d9ea8415b9de67f3`
- mountd：`c9f30d1ef19f79209bde4645f41a47d1bfe76755b058b62fc23f23efaae8eaa9`

调用实际 create/query/seal/live/output/release。只解析、映射两 ELF，不执行其入口。分配与归属、调度与停驻、guard 和 kernel-root 是局部替身；无控制寄存器/MSR 操作。两张独立表各有 5 个表帧、4 个栈页；init/mountd 分别有 3/2 个映像页。预检目标为栈顶下 256 字节处的单页内 184 字节可写区，不写入。

## 组合与断言

不是记录真实调度轨迹，而是按源码假设：已成功 BIND、只有 init 和 mountd 在用、常驻批量发放方、无保留状态短路、每项核验成功、尚未附加 deviced。非映射工作未模拟计时。

1. `installed_children.rs:154–207`、`process_init.rs:78–98`、`installed_authority.rs:67–76,159–185,315–324,347–350`：一次 live(0) 的地址空间子调用顺序为 init ×4、mountd、init、mountd。角色、任务和属主分开核验，不共享先前成功结果。
2. `installed_child_io.rs:71–83,126–156,273–288` 与 `installed_storage_broker.rs:345–396`：首次 pending 的时钟后，先做一次输出预检再核对一次租约；样本头时钟后，先刷新挂载租约再进入第二次 pending，在读时钟前核对一次租约及一次 mapped(worker)。分界为 `installed_storage.rs` 的 sample 内部时钟，未执行 sample 本身。
3. 独立计数版（限 15 s）中，核对根回调、表/数据帧归属回调与预检次数。全通过时每次 intact 按源码读 4×512 个高层项和 2×512 个叶表项，即每组 70,656 次 volatile 项读取（静态推算，不是硬件计数器）。错误角色及任务、模拟根不可用或帧归属不可用均拒绝；恢复后正常。每次退出释放 23/23 个帧。

```text
pre roots=8 table_owned=40 data_owned=53 output_preflights=1
post roots=15 table_owned=75 data_owned=100 output_preflights=0
pair roots=23 table_owned=115 data_owned=153 output_preflights=1
controls=role/task/root-unavailable/ownership-unavailable rejected; restored=ok
released=23 remaining=0 PASS
```

## 计时与原日志摘要

计时版（限 30 s）去掉计数插桩，预热 256 组，再轮换 5 种模式各 31 批，每批连续 256 组。仅在批次边界取 CLOCK_THREAD_CPUTIME_ID 和 CLOCK_MONOTONIC。下表为批平均值的分位数，单位 ns/组，不是单次长尾。pair 为直接测得而非两中位数相加。共享容器抖动较大；两轮均通过，无构建或执行失败。

| 模式 | init:mountd | 首轮 CPU p50 | 复验 CPU p10/p50/p90 | 复验墙钟 p50/p90 |
|---|---:|---:|---:|---:|
| init | 1:0 | 1932 | 1646/2146/4486 | 2148/4491 |
| mountd | 0:1 | 1997 | 1672/2459/4571 | 2463/4575 |
| pre | 5:3 | 19898 | 17841/20032/29404 | 20043/29410 |
| post | 10:5 | 42469 | 32921/38718/54818 | 38721/54829 |
| pair | 15:8 | 59958 | 52310/64328/93657 | 64333/93663 |

首轮分步执行与复验脚本使用相同构建参数，两个 Rust 对象 SHA-256 逐项一致。完整日志仅留 SHA-256：

- 首轮 ELF 构建 PASS `d548e6e717f18d06b0d248a7d94de348a87e3340d336365cfdd64bd363cae71a`
- 首轮 Rust 编译与符号确认 PASS `ed7dec3c9dd92e5b8cff301e72a2399433083b38ad417f5d11c3ab9c9d0742f3`
- 首轮计数 PASS `83e08bf4edd1aca9f54462302e26981cfa70bba1e9dd663edd81ec7485430924`
- 首轮计时 PASS `5e820794f5281adc83e9a45ef329fc0868f1dc2fb31d70503f7290647f8bf310`
- 脚本从指定树重建与复验 PASS `acbb0ac63012ac39e729dfb86687ed8275275949947f63e84d24992ca5a4d614`
