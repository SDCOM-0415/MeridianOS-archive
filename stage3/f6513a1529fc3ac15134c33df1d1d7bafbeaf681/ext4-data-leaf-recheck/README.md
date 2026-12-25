# ext4 公开资料快照：目标 inode 复读（宿主）

2026-12-25 UTC，主仓 `f6513a1529fc3ac15134c33df1d1d7bafbeaf681`。基线 `5ff9f9d221dfc32122ede6bd1c5df775f492fa9e`（树 `1dd5eeb82714142e0970f0a1389e920c598bdb0f`），以下专测对应独立候选树 `3b46454579e05590cdaabc9f9abe01e8ec0eeb6c`，不代替合入新基线后的整机验证。Linux x86_64 容器，Rust 1.85.1、GCC 14.2、Clang 19.1.7。无虚拟机、挂载、物理盘、图形界面或截图。

## 方法与结果

真实模块注册表、ext4 解析器、C 服务适配与 VFS。存储接口由宿主返回同一个重复使用的内存块，预先选定合成的普通资料视图；不测试 GPT 选盘。5 份 14×4096 B 内存样本，`/docs/note`（inode 33）覆盖 1、4096、4097、8192 B 及连续双块 8192 B；`/file`（同表的 inode 34）123 B。最后一块数据交付时换入另一份有效 inode（按 UUID、编号、代次及标准校验字段重算 CRC32C），另测该次复读 I/O 失败。新内容固定后再次打开，以区别有效变更和无效样本。

核心命令（两组均 `VFS_EXT4_DATA=1 SHELL_RAMFS=0`；外部宿主夹具不进主仓）：

```sh
make -s -j1 VERSION=dev BUILD="$out" VFS_EXT4_DATA=1 SHELL_RAMFS=0 "$out/shell-modules.cfg" "$out/generated/os_build_version.h"
# run.sh：rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=2
# module、ext4_probe、vfs_read；后两者加 --cfg os_vfs_ext4_data。
# C 适配与夹具分别用 gcc -O1 -fsanitize=address,undefined（LSan 关）及 clang -Oz；Rust 对象未插桩。
bash "$host/run.sh" "$out" "$fixture" before  # 基线
bash "$host/run.sh" "$out2" "$fixture" fixed # 候选
```

两套编译器各自给出相同结果（不叠加），候选提交后重跑一致。以下为各版本单套关键日志：

```text
PASS profile=before direct=328 opens=326 stable=270 prior_view=42 unverified=0 io=0 private=6 old_open=2 checks=17073
PASS profile=fixed direct=328 opens=326 stable=270 prior_view=0 unverified=42 io=6 private=6 old_open=2 checks=17577
```

- UID 高半、低半、GID 高半、低半、模式、代次、mtime 各 6 次，合计 42 次。基线只读一次目标 inode，发布原值；候选复读同一 256 B，变化则直读 `IDENTITY`、VFS `UNVERIFIED`。新增复读失败 6 次均返回 I/O 错误。失败时直读 info 和 8192 B 输出归零，打开结果归零，保护字节不变。
- 270 次成功：6 组 ×（36 组全宽 UID/GID 组合 + 原样 + 仅相邻 inode 变化 + 7 次新状态重开）。逐次比较 stat 的 UID/GID/模式和分段数据，关闭后句柄失效。0640 仍拒绝 6 次且不读文件数据。旧入口 2 次打开与 4 次 bulk 直读仍只读一次叶 inode。
- 同一构建目录 `make -j1 VERSION=dev BUILD="$out" VFS_EXT4_DATA=0|1|0`，依次针对普通 `obj/src/kernel/ext4_probe.rs.obj`、`EXT4_DIR_DIAG=1` 与 `LIVE_RESOURCES=1 EXT4_RSC_CHECK=1` 的 `live/ext4_probe.obj`。三组关态各两次 `cmp` 匹配原版；`llvm-size` text 依次 18893→19382、22643→23132、22223→22714 B，未增加外部符号。早期无条件/仅条件常量两稿均编译通过，关态仍增 482–484 / 5–7 B，未采用。`llvm-objdump` 普通 COFF 的 inspect 局部栈预留 0x298→0x3c8，不等于全路径栈峰值。`git diff --check` 和修改段相对链接检查通过。

结论：此宿主范围通过。只收紧已打开开关的普通资料入口；不证明路径、分配、内容或整个卷在两次观察之间不变，不提供身份授权、根卷切换、持久权限写入或系统服务启动；未测整机容量、客机启动或实盘行为。

## 全量日志及夹具指纹（SHA-256）

```text
8843572c974989fba87b03eeb9510d5d375b1f8b1772291edf02f132ffdf3662  logs/before01.log
aee5ba4b5c1b3bb4948ede4e884941d4b50d4a57e6879411bbcbe4ca72277369  logs/fixed-final.log
aee5ba4b5c1b3bb4948ede4e884941d4b50d4a57e6879411bbcbe4ca72277369  logs/fixed01.log
eb512297c47813db964e224165c422d5adf3ff0818f21c06a7d1c3581bb997f2  logs/gate.log
83f45a227d66144fcad4cbab4bff659eae7d13c6cef98ac7b912c397fcbbfeb0  logs/objects.log
43b83c19a4a1708af4a616981df811c7f89573ce193a21095d30f6ef7a3dd3ee  logs/precommit.log
2053e27b06c10ecf9b38b6fb26720460fa1ad37ff9f4c544b9637f3058207cd5  logs/stack.log
a14696d5f853191f1ab400bbe0b8831fca9b64485b9b73f933c3ef601eb6bdb5  logs/switch.log
25dc34dda2c911c2ab8c9d6d73f2dcfb58ff226c3e6006a91286c1d76765ad76  host/run.sh
6400d5d24d15a080dfd25c563f332b5e279cb6e82ea66d42265a8a159d1a7177  host/verify.c
ee86220a2e4246cf56fa695309414211d22f7dea58a938f4358798114a1e4557  n1.bin
a6c7dbade894540f152265b004f3d71e76c8115113204adf699e213662028934  n4096.bin
6c1303e1d63414a9671f4ace53ffb5055af018686254bbd5560d2dcee1f73d91  n4097.bin
aaa5481aaa54a2e41729d1ed75d59c0fe83a7889c02a8347a539d8ed1881bf6e  pass.bin
e0d62bc09bd0c6e829a80ff49ceb1186f244d9476045ae1de9fdd8d45d04b0f5  contiguous.bin
```

## 整合树复验

主仓 `f6513a1529fc3ac15134c33df1d1d7bafbeaf681`，树 `6a5ab37790dda92aa95e0b7ecd3137d5ad32393c`，父提交 `15ff3c8458d7d8e606710a0a771b00336a854d7f`。原真实源码和合成内存提供者在 GCC、Clang 独立复测均通过，不累计前面的同一批夹具。没有运行客机或取得截图：本项验证的是 provider 读取期间并发变动或 I/O 的处理，而非登录、卷挂载或实盘事务。

固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，独立干净检出执行 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [开关] all check iso usb`。分别为 `VFS_EXT4_DATA=1`、默认、以及 `RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1`。以下为关键宿主对照及完整日志摘要。

```text
PASS profile=fixed direct=328 opens=326 stable=270 prior_view=0 unverified=42 io=6 private=6 old_open=2 checks=17577
PASS profile=fixed direct=328 opens=326 stable=270 prior_view=0 unverified=42 io=6 private=6 old_open=2 checks=17577
extent.log:build/live/BOOTX64.EFI 1024512
default.log:build/live/BOOTX64.EFI 1018880
tight.log:build/live/BOOTX64.EFI 1031168
aee5ba4b5c1b3bb4948ede4e884941d4b50d4a57e6879411bbcbe4ca72277369  host.log
caeea8e2fe26918b51321e9c1aa1cdb1b236c049b89f45a31f698d76b18cb4dc  extent.log
512e2a4592fe4fd2200fe1f0ddbd5b4f2aa6b952d63abcb3ac72801a4ff052e4  default.log
b8a5f79eaf8fcf14e9780cfb5704401287e094b6373dbe1336d8908b4855d404  tight.log
```
