# 3A 子项补充：宿主前台程序输出与关闭后重开

2026-12-27（UTC+8），主仓 8242af2c884f334b4744bc40789c3d19cc45aead，验证基线 f28e665e26c7f89f30cbce1398c5ca2494ab5437，候选 tree 5d22ac6f9a90b4710cbc918e01180a684bbe65f7。独立 Linux x86-64 容器，Rust 1.85.1、GCC 14.2.0 + UBSan、Clang/LLVM 19.1.7、e2fsprogs 1.47.2。只用自建临时普通文件，未挂载、未接触块设备。不运行 QEMU，未使用 KVM，没有来宾画面。

**范围。** 实编原生程序，验证程序文件和用户映射；在宿主调用实际调度、进程账本、PTY、Shell、前台命令源码与双盘输出回调，CPU 切换、调用入口、终端、授权与控制器用夹具模拟，没有在 Ring 3 或宿主直接执行 ELF。模拟从登录后的合成声明开始，不提供真实账户凭据。只读部署介质与写端独立双盘是不同对象，使用相同的程序文件和合成 MRDSYS，不是同一根卷启动或真实的授权链。

**复跑。** 独立测试目录内依次 `bash qa/programs`、`bash qa/build`、`bash qa/load`、`bash qa/uefi-writer`、`bash qa/runner`。前台档实际构建 `make native-init native-mountd native-deviced native-logind native-mrdsh-output native-mrdargs`、本机时钟与生成版号头；UEFI 档按主仓 `docs/home-callbacks.md` 选项执行 `make installed-home-pair-libs`，三个库均通过。读端独立使用双源准入、锁定首账户及关闭后复核档，不将写端库并入只读目标。外部测试适配器、原始盘和产物不入主仓或证据目录。

**结果。**

- 前台 2 个编译档各 14 例，合计 28/28。正常与 WAIT 取消后续等各两次成功，每次实际走 3 次前台启动和等待、5 次提交（两次新建、两次追加、一次替换），其中两次委派给前台子进程。每场 109 次受限 HOME 写、45 次 fsync、一次登记收回。另 24 例无提供方、未授权、预留/委派/写/关闭/回收失败、非零退出、空输出和不同时间撤销均零写零刷。所有场次进程资源归还，`e2fsck -fn` 双卷检查通过；`debugfs -R` 私下核对两个输出内容、1000:1000、0600、单链接。只读部署盘和系统盘全盘及 HOME 分区外均未变化。
- 每场成功后先退还账本、撤销登记、关闭并退出写端，再由两个编译档和两种枚举顺序分别新起读取进程，使用本轮两份固定预案、驱动新队列身份、独立测试核准与双锁。16 次核对最新提交通过，读取系统文件与本批实编 Shell 逐字节相同，未向调用者交付用户文件内容，测试控制器未收到对同一目录内另一文件数据页的读请求。另有 48 次拒绝：非最新文件的旧事务、没有授权、返回系统副本之前末次重读损坏。拒绝不交付副本，读端零写零刷，整对盘读前后哈希相同。
- 这仅证明合成声明和测试设备下的宿主组合，不代表生产登记、来宾认证、同一启动链实际持久写入、断电落盘、硬件排他或跨重启验收。没有勾选整阶段条目。

关键摘录：

```text
PAIRED OK stages=5 events=13 collected=2 finishes=5 commits=5 aborts=0 pairs=10 locks=10 reads=3450/3774 writes_home=109 fsync_home=45 pin_acks=5 retire=1
PASS host integration cases 28 write-accepted 4 zero-write 24 fresh 16 refused 48
```

本次联测完整日志 SHA-256（仅留摘要）：
- 01-programs.log: `c1799daea1c298d92658577ce4d15ff389f4e7ac57ea89a0a65f2bee96ecb7ca`
- 02-readerbuild.log: `feb546643ca0bff0b569e23e86b4f23cd7e3f34b542764a2801d3d5ee620664f`
- 03-native.log: `ee55c0735f220a4a1b74acd1bf9cd2ad930d1647ca361304f1a3247276059165`
- 04-output-libs.log: `ba462c6d4073d6194939ebf5f7cae7090cd5f7c0da58d0dcf95313cabf06d88d`
- 05-integration.log: `d655066796d01b0c519cbcf1c7adae226dcafd01208bbf95431583f36b818bd4`
