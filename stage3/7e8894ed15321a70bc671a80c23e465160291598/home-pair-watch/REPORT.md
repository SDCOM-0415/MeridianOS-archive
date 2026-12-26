# 3A：已安装双盘 HOME 只读队列与清单复核

- 日期：2026-12-26 17:53–18:04 UTC（北京时间 12 月 27 日 01:53–02:04）。
- 主仓：`7e8894ed15321a70bc671a80c23e465160291598`。独立测试基线 `934a5262b2af7aa987b95911e33f95a2539992c4`，测试树 `a0d560c0531c17272923c57384d37f83f1f2f7f2`。
- 环境：x86-64 Linux 云端容器，rustc 1.85.1、GCC 14.2.0、Clang/LLVM 19.1.7。纯宿主与 COFF 编译/链接检查，不启动 QEMU，无加速、无画面或截图。只用内存合成元数据，没有访问真实磁盘、账户或凭据。
- 结论：两个宿主编译档各通过 **680 例**，包括应拒绝与失效的情况。只验证独立 `Watch` 观察档，不是双盘启动、真实部署授权、持久账户、写盘或路线图验收。

## 方法与命令

按主仓 `docs/home-provider.md` 独立编译规则使用未改动的 `meridian_installed_root` 与 `meridian_home` 依赖。以下命令在主仓及同级临时夹具目录执行，夹具不写入主仓。保留的主要命令及编译参数：

```sh
bash ../qa/all
bash ../qa/shapes
bash ../qa/parity
bash ../qa/cross
git diff --cached --check 7c1209a61b45033f351a26dcfdc6a4c465db1525
```

- `rustc --edition=2021 --crate-type=rlib --crate-name=meridian_provider -Dwarnings -Cpanic=abort -Copt-level=2 -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1 --cfg os_home_provider --cfg os_home_pair --cfg os_home_pair_watch --extern meridian_installed_root=libmeridian_installed_root.rlib --extern meridian_home=libmeridian_home.rlib src/kernel/partuuid.rs`，分别为宿主和 `--target=x86_64-unknown-uefi`。另核对非观察双盘、单盘与默认分区档的 metadata。
- 测试适配层直接包含原始 `virtio_blk.c`，只代替 PCI、端口、DMA、时钟等硬件边界。C17 用 `-Wall -Wextra -Werror -DOS_EXT4_PROBE=1 -DOS_INSTALLED_SELECTION=1 -DOS_INSTALLED_PAIR_WATCH=1`，GCC 用 `-O2 -fsanitize=undefined -fno-sanitize-recover=all`，Clang 用 `-Oz`。宿主 Rust 驱动按两档分别链接，执行 `python3 -B matrix.py` 与 `python3 -B shapes.py`，输入临时目录。
- 用 `clang --target=x86_64-pc-win32-coff -O2 -ffreestanding` 编译普通、Live、部署、双盘观察对象。以 `-S` 和 `cmp` 对照关闭观察时的基线驱动，`llvm-nm` 检查符号。`lld-link /nodefaultlib /noentry /dll /opt:ref /export:check_pair_v1` 单独检查由测试对象调用的 `Watch::begin/current`，使用外部 HAL 导入表，仅分析链接结果，**未加载或执行 DLL**。

## 观察结果

合成两台传统 Virtio 控制器，各报告 131072 个 512 字节扇区，只提供首尾 67 扇区 GPT 元数据与初始化标记读取。驱动执行实际的 `os_disk_init_v1`、队列协商与读取、设备清单复核，真实 Rust 分区扫描器处理保护 MBR、主备头和主备表。合成 Site 使用预设布局、BDF 和本次初始化的易失身份，不接入签发方或登记，不构造会话许可。两盘的主要分区故意同为第 5 槽、LBA 2048，不能用盘序或地址区分。交换 ROOT/HOME 顺序、有无 ESP、介质变更计数 0 或 3，共八组。

```text
PASS gcc   cases=560 valid=8 expected-rejected=264 retired=288 reads=7600
PASS clang cases=560 valid=8 expected-rejected=264 retired=288 reads=7600
PASS gcc   extra GPT rejected=120 reads=1150
PASS clang extra GPT rejected=120 reads=1150
```

- 每档 8 组持续有效的观察各采样 10 次；264 组在建立时拒绝不一致的部署记录、角色、绑定或范围。288 组在观察后发生队列更替、设备/能力/状态变化、介质代次变化等，含扫描中变化。原对象失效后不再读取，恢复旧值不重启。无效队列的 C 输出清零。
- 每档额外 120 例分别核查分区属性、额外分区、类型、起点、长度、PARTUUID、磁盘 GUID 和 ESP 的属性或缺失；变体均重新生成主备表和 CRC。每档共 8750 次清单读取，不计每例初始化的两次读取；适配层断言所有介质请求均为读，写入和 FLUSH 请求均为零。
- 三种非观察档的驱动汇编与基线逐字节一致；新增两个 C 符号只在观察档出现。缺少部署选择、定义 Live、非法档值及未启用双盘库的 Rust 观察档均被拒绝。独立 Git index 复放补丁后树一致，文档 14 处相对链接及锚点通过。

## 初次失败、修正与未验证范围

- 基线双盘库的目标对象引用 `core::slice::index::slice_end_index_len_fail`。改用固定数组上的有界迭代，再核对不再引用该越界处理符号。
- 初次 COFF 试链接缺少 `os_disk_read_table_v1` 等磁盘布局符号和 `memcmp`。补入主仓 `src/boot/disk_layout.c` 与运行库，试链接导入表列入已有私有事务代码引用的 `memcmp`。裁剪后 `llvm-objdump -p` 仅留下 10 个外部硬件/日志/时钟符号，无 `memcmp`；映射文件包含两个观察接口、部署清单、GPT 扫描及 Watch 的两个入口。只证明观察路径的裁剪链接；完整写入方的 freestanding 运行库依赖未验收。
- 未运行整机、双固件或真机；没有验证介质独立性、排他硬件绑定、ext4 实际卷、会话、刷盘或断电恢复。现有单盘部署路径未改为双盘，两个设备均不能由此档写入。

原始日志只留 SHA-256；同结果的复跑不累加例数：

```text
1964eb155bb2f2cf2580a21ec8ac435e878fc1c747f786e2d7ddb7754d9b5c0f  build.log        初次对象编译通过
9bd328bc0088b62e1acd8e6f87ca243b5b184ef965826063b0987b5f37880917  matrix.log       初次生命周期矩阵通过
2f3b70313f980e71337d15f7bba1fd44601b3b268c13d09c5cdcae3ede8caf99  cross-first.log  初次试链接失败
075eb82668e856aa6a9d26e08b284b8ddae5ffd4664567afca49fe00a4ff844e  all.log          编译与两档矩阵通过
81293538dced097d2407bd8a45ae9a74753ac21a8bc3f03cbd00f776e690ff5b  shapes.log       额外 GPT 对照通过
807858a9dc738d3ea58afe809b803655b791bda3c923dd62a74dcb348d04b686  parity.log       汇编一致及编译限制通过
663b38db4d26672da15fb4c661f17f8ad222df1832a75634468dced6a34d962b  cross.log        观察路径裁剪试链接通过
```
