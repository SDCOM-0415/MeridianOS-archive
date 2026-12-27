# 3A-3 · 离线 HOME 写回执和同名 RAMFS 订阅隔离

2026-12-27 17:19–17:22 UTC（北京时间 12-28 01:19–01:22）。主仓 `3355272730fd0e1cd943d163abdc4eb268d01d22`，树 `b3e4e7bfc957da5f061ee5839aa5a6a065486f37`，编译时干净。Linux x86-64 自有容器，rustc 1.85.1、Python 3.12.16、e2fsprogs 1.47.2。自建未挂载的 24 MiB 稀疏普通文件，排他锁、4096 字节整块、宿主 fsync。无真实盘、登录、设备、QEMU、加速或屏幕；无截图。只测宿主功能，非阶段验收。

**通过：** HOME 写入与 RAMFS 订阅互不串报；**未实现：** HOME 文件与目录的应用订阅。没有把两个不同的来源接成一个通知接口。

## 操作与断言

- 仓外夹具：`bash qa/build 2`、`bash qa/build z`、`WATCH=clear` 的 A 卷建目录与写文件预检、`bash qa/run 2`、`bash qa/run z`、`cmp logs/check2.log logs/checkz.log`。不使用挂载、启动或测试镜像脚本。主仓工具固定值 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，本项直接编译源码。夹具非仓库命令。
- `rustc --edition=2021 --crate-type=rlib -Dwarnings -Cpanic=abort -Copt-level={2,z} -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1`。分别编译 `src/kernel/ext4_probe.rs`（os_ext4_ordered、os_ext4_home_create、os_ext4_home_output）和 `event_set.rs`、`vfs_read.rs`、`ramfs.rs`（后三者开 os_ramfs_notify，VFS 另开 os_ramfs_fds、os_ramfs_multi_watch，VFS/RAMFS 同开或同关 os_ramfs_shell_commit）。用同一宿主进程链接四库；夹具只提供串行上下文、模块转接、合成请求和普通文件 I/O，不替换提交、VFS 订阅和事件集合逻辑。
- 每档 292 组，分别运行 Shell 保存通知关/开 × 无订阅/已确认清空/仍有待读位。逐组逐字节比对事务结果、读写刷盘轨迹、全部卷内容。A 为卷内 HOME，B 为单独 HOME 的路径规则，不是已安装卷。逻辑路径同为 `/home/reader/notes.txt`（合成）。在每次传输前后核对 RAMFS 精确文件、父目录、兄弟文件及祖先目录的代次、待处理位与事件集合；故障返回后也复核，不依赖屏幕文本。
- 对照：RAMFS `touch` 和 `cp` 各新建一次，各回显一次 `File created in RAM.`，重复 touch 静默、cp 冲突为 `Destination exists.`，与开关无关。仅开启保存通知时这两次新建推进相应文件和直属父订阅。VFS 替换和追加均能触发文件提示；旧确认不能清除新提示，退订后写入仍成功。
- HOME 路径：两种布局分别新建、追加、等长同内容覆盖、缩短覆盖。另测放弃、空输出、块超长、追加溢出、预读失败、八次刷盘逐次丢失应答、清洁刷盘后每次读失败和末次读回的正文/尾部单字节错读。只在独立一次性文件上试验，不重放未确认请求。独立重开以 `e2fsck -fn`、`debugfs -R 'stat …'`、`debugfs -R 'cat …'` 和整块尾零核对，复核前后文件不变。

## 结果（每个优化档，非双档相加）

```text
292 groups x 6 = 1752 calls; equal result/trace/media comparisons=1460
dirs=2 success=8 denied=10 abandoned=2 unconfirmed=270
lost flush replies=32 post-clean read failures=230 last-read mismatches=8
A create/append post-clean reads=62/59; B=56/53
create cumulative writes=1,2,10,11,18,19,28,29
existing cumulative writes=1,2,6,7,10,11,16,17
fsync=12768 block writes=36624 poll checks=531712
e2fsck clean=36 debugfs calls=64; unconfirmed but visible samples=16
```

每档 270 组未确认均未返回成功回执。抽取的 16 组（末次刷盘丢应答、末次读取失败、最后数据块首尾字节分别错读）在新副本上仍能读出完整新值，不能据此补发成功或推断已回滚。两档对照结果一致，无意外失败。另检查 `docs/home.md` 的写回执边界候选：`git diff --check`、补丁反向检查、Markdown 结构与新增 4 条链接通过。

**未覆盖：** 当前没有绑定会话与挂载代次的 HOME 事件源。MHO1 的提交答复与独立的 `check_saved` 不是订阅。本项未运行生产登记、进程、MHO1、配对卷读者、来宾、掉电恢复、真实控制器或硬件屏障；未作相应验收，不勾路线图。功能代码未改。

## SHA-256

```text
O2 build       01ac8c0c53e70e15735353ccefe01d0479b81c8cce6c36d9e9b3b51c86fcce36
Oz build       cf55d4b95c2694322c03ba3a3a252c09dc229c1b722167cfb7dadc4c9b1d6dcc
A precheck     66c809cd45626afba0ef79acb9eb7ae55cd3a4c8e4939e5dd3605479acd640a8
O2/Oz each     b031e6c108b214fd4dd75be93a0ff7e5c386fcaea0ba38181d846e30f232c80f
raw adapter    a5c219dec51dc16b569cc6612ed699908b989c8712cdc6042e772f8ce50ee790
I/O order      d6bcca312de53cbac5fdf397d424e8bb0565edb02df2de1fcacea5fbba458344
docs candidate 56dcf3519cb05f6f446ac6c1f6f662a7207e3b8f080f2a57ddec9d392fe8896b
docs check     9c21984d8a01c2a65ac794db5b5470c8fe9a5a485ad54f40f9770f05cd3284f5
```
主仓后续文档提交 `679e376583a9a0f02961668de20850629134627f` 只更新 `docs/home.md`，无可执行源变化。该文档在同步最新 main 后通过补丁差异、Markdown 和四条链接检查。测试仍按实际源码基线归档。
