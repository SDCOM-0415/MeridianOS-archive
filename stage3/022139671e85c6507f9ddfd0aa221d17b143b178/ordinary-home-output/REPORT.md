归档对应主仓 `022139671e85c6507f9ddfd0aa221d17b143b178` / 树 `45d5a1e182d4ebef3697819f087935b753c9ac43`。独立索引重放与 29 份发布对象一致。

# 3A-4 普通前台输出与独立双盘 HOME 回调联测

2026-12-27 01:57–02:10（UTC+8）。正式基线 `7e8894ed15321a70bc671a80c23e465160291598`（树 `a0d560c0531c17272923c57384d37f83f1f2f7f2`），候选树 `45d5a1e182d4ebef3697819f087935b753c9ac43`。测试在 Linux x86-64 独立容器内进行。Rust 1.85.1、GCC 14.2.0、Clang 19.1.7、e2fsprogs 1.47.2。

**结论：进程侧与双盘回调侧的宿主联测通过，不是来宾验收。** 默认构建、模板均不注册写提供方。未接真实设备、未用登录秘密、未跑 QEMU，无来宾截图。不能据此认定生产登记、普通用户认证、同一根卷的启动与写入、跨重启存储或断电恢复已完成。

## 组合及构建

- 两项原始改动按任意顺序应用在上述基线均得到树 `014d64f3ba86e6b61df5dcac6e772c8a54951cea`。加入配置隔离、v1 字段布局断言、分帧和说明后得到候选树。独立索引重新应用候选补丁得到同一树，29 个路径；空白、5 份 Markdown 的 55 处相对链接和 12 个锚点通过。保留基线双盘观察和拓扑检查。
- 依照主仓 `docs/home-callbacks.md` 的完整选项运行 `make installed-home-pair-libs`，3 份 x86-64 UEFI 独立库编译通过；未选输出档时拒绝此目标。进程与地址空间的 UEFI 对象分别实编，含输出与授权的进程对象导出 v1 登记及复核符号，普通命令档不导出。独立观察库保留严格扫描器；回调库不重复导出扫描器，两档同编按预期拒绝。以 `make -n` 核对默认和独立部署目标均不自动链接回调库，未作全系统链接。C 侧 19 处大小与偏移断言在 GCC/Clang 宿主及 Clang COFF 目标上通过。
- 实编 `make native-mrdsh-output native-mrdargs`。输出 ELF 与宿主只读程序夹具逐字节一致，SHA-256：
  - mrdsh：`6972009ea7c9bb46bbe8e875059ea7e60bac7d3b6863ad23ef878151d493a415`
  - mrdargs：`4b1c134fa32caf00cf6a4a9e70930ca5057f26245c5e70da4b9d29bc6a520664`

## 用例及边界

- 使用真实进程账本、调度器、PTY、用户映射、受限调用、Shell 和前台命令源码、回调与 ext4 事务。宿主只模拟 CPU 切换、登录后授权与存储控制器；读取已准备的只读部署夹具来审阅和映射程序，未直接执行 ELF。部署夹具与输出用的独立系统盘、HOME 盘是**不同对象**，刻意不在封存卷上叠加写服务。会话由合成声明提供，不证明真实登录或真实设备授权。
- 在私有目录制备两个无挂载的 32 MiB 稀疏普通文件。系统盘只读打开，HOME 是唯一写目标；两个 24 MiB 分区均位于第 2 个 GPT 槽、起始 LBA 4096。每场复核部署盘和系统盘整盘摘要、HOME 分区外摘要、两个卷的 `e2fsck -fn` 结果。重新打开文件验证内容、1000:1000、0600、单链接。停用两次只释放一次登记。
- GCC（UBSan）和 Clang 各 14 场，28/28 通过。正常及取消 WAIT 后再等待两种成功路径在每档各 1 场，每场 3 次前台启动及 WAIT、5 次提交（2 次新建、2 次追加、1 次覆盖），其中 2 次委托给已回收的前台子进程。每场成对加锁 10 次，HOME 写 109 次，预刷与有序刷盘合计 45 次。两个文件分别为 `hello\nworld\np\nchild text\n` 和 `replaced\n`；另一次前台输出仍返回终端。
- 每档另 12 场：无提供方、未获同意、预留拒绝、委托拒绝、写入拒绝、子进程非零退出、关闭拒绝、回收通知拒绝、空输出，以及申请中、子进程中、WAIT 前撤销。全部零写、零刷、整份 HOME 摘要与初始值相同。每场任务资源归还。
- 初版 GCC UBSan 正常保存曾触发线程栈哨兵。保留 4 页栈、所有检查、UBSan 和哨兵；把登录回执与服务复查分帧，缩短设备许可副本和工作任务检查的同时存活时间，父表比对改借用。复基后全部重测，深层回调采样的最小剩余空间 GCC 1895 B、Clang 2071 B。仅为宿主采样，不是最坏情况证明或真实来宾预算。另有早期宿主夹具链接输入、目标头搜索目录错误，修正测试命令后复验。

## 摘录及日志 SHA-256

```text
PAIRED OK stages=5 events=13 collected=2 finishes=5 commits=5 aborts=0 pairs=10 locks=10 reads=2910/3774 writes_home=109 fsync_home=45 pin_acks=5 retire=1 sampled_room=1895
CHILD case=WAIT_CANCEL launched=3 waits=3 writes=8 checks=0 pending-resumes=3
PAIRED REVOKE_BEFORE_WAIT stages=1 events=3 collected=0 finishes=0 commits=0 aborts=1 pairs=1 locks=1 reads=194/222 writes_home=0 fsync_home=0 pin_acks=1 retire=1 sampled_room=2679
```

```text
2250bac07b06855ffcd21133d206c76c692fc5c1ee8cbe7f352d1e1a03892296  target-proof.log
840a2d8e46d3e85915d2b268e40432be8e7bf10851da813ede7d31dd5601bb7c  final-clang.log
f0697b4c12132f8f1e6d24fd041d42dbf9cabde82db364bea4f6fe145e300aab  final-gcc.log
053aa741ced4d337afda2325178e3d408dc5309fe1eaf550ed0ade1afeffba76  proof.log
7b92f261885b99a73edcf8b2fa00ff1f5bad783e203b8e5784292d37ef607ff1  patch.log
1149ab69984b40837359f8487404c463f01014660d6cf70371b02023f78a32b0  links.log
056063ba07791d813ad729ff2611707ddc04d76903cbc10a184a2f8f4259a288  abi.log
0d2f49ab5157d9201d4a8eeb82d14b3e5b8d25f76e4b082e66730e772a13278d  probe.log
ae5e9544428e53c521c6b3a323204d63eb588ce10a077ce7d1685ac385f1ab0f  preview.log
```
