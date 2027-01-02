# 独立双盘：双源准入后的原 ROOT 封存页借用

日期：2027-01-03（UTC+08）。主仓 `010677647671caa384c2a216a25fe8db1502a450`；受测树 `6a8868f219ddd6af155264821e896bb3bd9a5875`。隔离 Linux 宿主（Rust 1.85.1，宿主和 x86-64 UEFI/COFF 两种目标）。

显式档借用受保护 D-029、原独立双源准入、同一个原封存和持续的两个物理守卫；成功只给可信 BSP 一个经原封存复核的私有整页副本。错误即清零并消费旧借用，先销毁封存再释放物理守卫及传输准入。没有写入或刷盘能力，也没有面向用户程序的入口。旧观察仍只可观察并退役。

## 结果

- `MERIDIAN_SRC=<同版工作树> bash matrix.sh`：O0/O2 各 29 项，58/58。Rust 使用真正的 `Admission`、`Controller` 与新借用接口；C 驱动和独立保管方用宿主模拟，块内容来自同一对实际 ext4 测试文件，不代表可启动批准。读一页／两页分别额外访问 ROOT 1／2 页，HOME 在准备阶段两次身份页，不因借用增加。反例覆盖页前/LBA 不对齐/分区末尾/空闲页零读取、双盘守卫撤销、HOME 队列换代、ROOT 内容改变、短读、读中撤销、复制后撤销及回程 D-029 失效。任一失败阻止二次借用并把原缓冲清零。以原模拟 C 预算计每窗最高 446/512；不是实机时延。
- `ROOT_LOAN_FIXTURE=<原双盘普通文件目录> bash raw.sh`：4/4。两个独占加锁且只读打开的真实 GPT/ext4 文件由实际 GPT 扫描器读取；正确的已分配 ROOT 页逐字节匹配，空闲/越界/未确认页拒绝，后者不读盘。两个文件操作前后 SHA-256 一致。这里测试的是 ext4 封存读端，不是双源来宾准入。
- `MERIDIAN_SRC=<同版工作树> bash cross.sh`：UEFI/COFF 交叉编译常规分卷观察库和显式借用库；另将实际 Controller 与 RootPages 的泛型调用链实例化成 COFF 对象。检查存在原准入、配对守卫/读借用引用，没有写入或刷盘引用；未链接真实部署方。缺分卷前提、缺双源准入、混入 HOME 写端，各档拒绝。
- 复跑旧只读分卷入口宿主矩阵：O0/O2 共 34/34，保留原先观察后退役的结果。 `make -j8 BUILD=<隔离目录> all check` 通过，含 23 项 Python 检查及控制台/Shell 检查。没有生成 ISO 或标签。
- 本批没有真实来宾发布者或可写 HOME 保管方，没有启动 QEMU，不能称正式挂载、登录、会话、HOME 写回或双固件通过。首次宿主编译误用了控制器方法，改用实际 `prepare` 后通过；交叉探针初版把库内的确认符号当作调用者直接引用，改为分别检查两个对象，私有单次门也固定为库内函数后通过。没有把早期失败计入通过。

复用的宿主辅助 `custody.rs`、`enrollment.rs` 和旧矩阵见[既有双源证据](https://github.com/SDCOM-0415/MeridianOS-archive/tree/8872a5e1a2412dd736758b2f8e421365c66491f6/stage3/b438e158ddca0a306e44299e406c0d10c0147bc2/split-home-trusted-boot-entry)。完整 GPT 夹具复用[双固件无保管方负例](https://github.com/SDCOM-0415/MeridianOS-archive/tree/aa4a8d7952f19a2c5ca097fde5c6f945a0e937a0/stage3/b438e158ddca0a306e44299e406c0d10c0147bc2/split-home-dual-firmware-denial)同一测试介质布局。本次只归档源码型测试、关键日志和完整日志指纹，不发布磁盘或核准数据。

## 完整日志 SHA-256

| 日志 | SHA-256 |
| --- | --- |
| first-host | `60b055b59d22d05cc19a816e17e0bcbaa63a509f25e4b3ad008308e342c30c9b` |
| first-mono-check | `7f965faacfdd5664ca7efcad4a2a46352afce16bda44caa3a0cecb7f36747504` |
| host | `3d222ef94c75cdddb00492da5e947a41392d9ad36c3c45850f7e75b9b6cc9fde` |
| raw | `853aeee5ee2b392b0acc93b6ac89f5405ccbfdb191b93ea5f91cc78b1fec680f` |
| cross | `4a35b904ecd2a6715fb4aa2aca340936ebbbe1dbb351c4e5feade14d0f8a9f8d` |
| prior | `73fbef3d4e8125e91db0cd69e5b304ed767f0fa2ca0b2b5588ceb5604ca54c22` |
| default | `977081e3c62cf499bb547fb0719c2c00eb78191f240efba755853399db037a9f` |
