# 双盘 B 的 HOME 输出租约：宿主验证

2026-12-26 UTC。主仓提交 `e12076aa1645d625407218c8c9e57fd073c5c3a1`。独立基线 `7a539d1d589d629071f59324c4829b125a8d6786`（树 `81161fa4f139b6e75d8ec48d9f6ad374d6ab1300`），双盘候选树 `974326ae5498a38446cf66ac60abf940f5bab662`。与私有回调树 `6f84151fc99faed07d9903f2d8e3f62338611656` 双向重放均得 `4b76ab8d67411359f99da05508b44808a67fc3b4`，组合仅验证编译，未注册。

Linux x86-64 容器，UID/GID 1000:1000，rustc 1.85.1、Clang 19.1.7、Python 3.13.5、sfdisk 2.41.5、e2fsprogs 1.47.2。仅对独立自建的未挂载普通文件测试；无物理设备、QEMU、加速或截图。进程、授权与控制器代次由夹具提供。**没有测试真实登录、启动系统、来宾 I/O 或掉电持久性。** 原 D-029 单盘只读启动不作为写入目标，未改动其选择、终端、驱动或服务。

## 方法与结果

- 按主仓 `docs/home-provider.md` 编译三库，第三条增加 `--cfg os_home_pair`。以 `rustc --edition=2021 -Dwarnings -Cpanic=abort -Copt-level=2` 分别编译宿主与 `--target=x86_64-unknown-uefi` 的私有库。通过 `llvm-nm -g --defined-only` 核对两目标默认/Live 扫描器的 C 导出不变。缺少独立提供方或混入部署选择、服务、系统读取、GPT 诊断共五种配置按预期被编译器拒绝。两篇文档 17 处链接及差异格式检查通过。
- 宿主执行 `python3 -B check.py paired`。用 `mke2fs -t ext4 -b 4096 -I 256 -N 256 -J size=4` 建两个 24 MiB 测试卷，原事务预制锁定 MFAC 与 HOME。用 `sfdisk --wipe never --wipe-partitions never --no-tell-kernel` 制两张各 32 MiB 的独立普通文件盘，系统盘含 ESP。ROOT 与 HOME **同为槽 2、首 LBA 4096、49152 扇区**。系统盘 0400/O_RDONLY，HOME 盘 0600/O_RDWR。双锁顺序固定，核对另开文件描述符不能争锁。每次传输复核原文件身份、模式、单链接和容量。写与 `File::sync_all` 只使用原 HOME 句柄。最终双盘测试所在文件系统为宿主 ext4。
- **双盘 126 项：发布 3、零写拒绝 100、未确认隔离 23。** 新建、委派后追加、覆盖后分别独立重开，用 `e2fsck -fn` 检查两卷，`debugfs -R 'stat /user/notes.txt'` 和 `cat` 核实 1000:1000、0600、单链接及 6/19/12 字节原文。拒绝包括同内容换 inode、任一端 GPT 错误、重新计算 CRC 的额外分区、代次和许可变化。拒绝项比对 HOME 整盘；其中两例已有一次预刷盘，没有写请求。各道屏障分别注入实际 2048 字节短写、刷盘成功但应答丢失，另注入写后撤销、代次失效与终验失败等；均在解锁前隔离且原提供方拒绝再用。故障副本逐例独立。
- 每一例比对系统整盘、HOME 分区前缀及后缀，正常矩阵前后 SHA-256 依次不变：`788c0dff253e3deabf12d4c14d5746affec5a7ec5a227bd49ed3513e534f9fe1`、`c0015b63f2151bc2263bd79db6026d984ff1bc983d161a6382207b3dc3a4b90b`、`04286f6b9283498ede7cd08be59c2364ce86497116eada5ae837e944344ade0a`。另以原单盘离线宿主夹具重跑 A/B 210 项：发布 8、拒绝 178、隔离 24。单盘回归使用临时内存文件，不作为持久性证据。

```text
create published locks=2 reads=[582, 773] attempts=29 writes=29 sync=[0, 1, 2, 10, 11, 18, 19, 28, 29] result=Ok(())
append published locks=2 reads=[582, 734] attempts=17 writes=17 sync=[0, 1, 2, 6, 7, 10, 11, 16, 17] result=Ok(())
swap-home denied locks=1 reads=[194, 228] attempts=0 writes=0 sync=[] result=Err(Rejected(8))
partial-1 quarantined locks=2 reads=[388, 485] attempts=1 writes=1 sync=[0] result=Err(Unconfirmed(RecoveryFlag))
flush-8 quarantined locks=2 reads=[388, 501] attempts=17 writes=17 sync=[0, 1, 2, 6, 7, 10, 11, 16, 17] result=Err(Unconfirmed(Clean))
TOTAL 126 {'published': 3, 'denied': 100, 'quarantined': 23}
```

## 原始日志 SHA-256

- 初版两目标库通过 `a453d4f4295d7b4ae791b145d3bc98132d8f2192be9eae430e0d695575953309`，适配器编译通过 `e9adfca5d2bc5a65568fd67da560ce7b265dca060bd0ff4b06a3b65420032431`，内存文件 15 项预检通过 `f34a09da731b14421f166d0326b4e20c1830bfa444135f2ae5c10ddfdb200b0d`。初版双盘 125 项及单盘 210 项通过 `216a62cce8358992d09182f43a841feca7e5c4b6f7c043ca925fe693fd3a67e5`、`d5bef4a0b987949f585ec2cfa9903351ff556cc87d907cf6446d4d39fa0ddde7`。
- 将请求序号留在账本核验，存储另核创建标识；去除双盘对 ROOT 输出地址的回退。最终双盘 126 项通过 `16afb20d8417cc8ef2235a9180c0e1ce34612b4feb3bcdbc9c38e50ba856b0ba`，单盘 210 项通过 `c6f48dbee0c11e0759da5088b140eda2bfd2f4bd2584e6b0c723ffe7bc7dea47`。初版计数不累加。
- 首轮组合测试检出遗漏 `vfs_read_abi.rs`，编译失败 E0583，`40b396311886aa3380ee423388caf87d7667f85583b1bdb2b9296674681b3b21`。补导出原有文件，不改源码，双向重放、两目标私有库、组合编译、导出和文档检查通过 `8dc586788760022c8e8b3ad9292d6a30f3b3a443de1747bef7f0486d7fb73d7b`。预期配置拒绝的前 3 份日志相同 `0f3c121a0ba79f3f7f29c52e699b1de5d344989834df9af0f819b415a2ff4a6a`，后 2 份相同 `cd21dc746d6b51d9c9cd4089664c3ef1977b8141801c6457d38c3869b5bd8338`。

## 发布复核

正式基线的干净重放树与上述双盘候选完全一致。独立使用自建宿主 ext4 普通文件再跑 126 项：3 次写入后重开验证、100 次拒绝未写、23 次未确认隔离（重复样本，不和原矩阵累加）；三份 UEFI 目标库编译通过。该批不接生产、没有运行双固件或普通会话。

- 独立宿主完整日志 SHA-256：`a278c979b323683682954b9177ca1eb7cb1fc145a1d046789deadf9738df704e`。
- 独立 UEFI 编译成功、无诊断输出，空日志 SHA-256：`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`。
