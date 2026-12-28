# S3-BOOT 子项：部署只读 ext4 指纹容量预检

- 2026-12-28，独立 Linux x86_64 容器，未启动虚拟机。Rust 1.85.1，GCC 14.2.0，Clang/LLVM 19.1.7。
- 主仓基线 `02922e6309e280b8f5134c8b7dae1640f4709ae7`（树 `fc08f7be196472b3e58755d797cfa166874ada08`），候选树 `3f555a122320fc3a28260e572876e532f547b8b9`，差异 SHA-256 `66330fb9d0d4333e49bac340e6249855b86c9ca36a98ec676d74b5f03e6f65e7`。仅 `src/kernel/ext4_mount.rs`、`src/kernel/ext4_system.rs` 和 `docs/installed-system.md`，无新 ABI、无主仓测试文件，未改写入路径。
- 结论：本子项在下述宿主范围通过。不是实际存储设备、启动、选择器集成、完整清单、挂载、认证、可执行程序、来宾或双固件验收。无用户数据、授权记录、部署封装、分区镜像或截图；不更新阶段勾选。

## 为什么只是把已必拒的情形前移

1. `ext4_probe.rs:245–259` 已强制无高位块数、`free_blocks <= blocks <= 32768` 且 `blocks - free_blocks > 4 + inodes / 16`，前四块与 inode 表是固定元数据；根目录至少再占一块。8192 inode 的固定部分是 516，最小可过超级块计数检查的已用量是 517；含 `/home` 与 `/root` 两个不重叠目录时最少 519，尚未计算任何系统文件。4096 inode 固定为 260，余量最多 252，不表示其余所有要求已满足。
2. `begin` 继续按原顺序检查超级块、预期 UUID、同类卷重复、组描述符和根 inode。组描述符须与超级块同一空闲数。位图必须通过 CRC，整张 32768 位图的零位数须等于空闲数，且卷尾填充位和固定前缀全部为 1（`bitmap`、`check_block_bitmap`）。因此原 `pin` 遍历 `0..blocks` 所见的已分配块数只能是 `blocks - free_blocks`，否则在遍历前就会拒绝。如果超过 `Seal::EMPTY.ids.len()`，旧代码必在第 513 个已用块的受检槽访问返回 `TooSmall`。
3. 候选只在部署私有的 `begin_bounded` 复用上述计数作拒绝。独立 HOME 的 `os_ext4_probe_installed_home_v1 → anchors`、两布局 ROOT 的 `ext4_system::capture`、每卷 PREPARE 的 `pin` 和 PREPARE/RECHECK 的 `anchors` 均消费这一判断。普通 ROOT 初选和维护探测仍是 `os_ext4_probe_v1`，未改全局 `begin` 或独立离线日志检查。未增加借块；未删除位图、目录、逐块确认或逐项槽位验证。低报不能让位图验收放行。若既超限又有更晚的位图、目录、权限或 I/O 故障，首个失败原因可能变成超限，早期探测不再报告可用；未把任一拒绝改为通过。未用计数作为挂载凭证。

## 复核

使用同一源码基线和应用差异的两个工作树，另建两个空输出目录。运行：

```sh
git -C "$before" apply --check "$patch"
git -C "$next" diff --cached --check
bash objects.sh "$before" "$next" "$objects_out"
bash host.sh "$before" "$next" "$host_out"
```

- `objects.sh` 用仓库 Makefile 编译 x86_64-unknown-uefi 对象，`EARLY_ELF=1 EARLY_RUN=0 EXT4_PROBE=1 EXT4_DIR_DIAG=1 EXT4_JOURNAL_CHECK=1`，另切换 `VFS_EXT4_DATA=0/1`。基线与候选共 4 个部署对象编译成功。普通和 Live 诊断对象各两档共 4 对逐字节一致。只编译相关对象，不是 PE 或引导检查。初次查看目标的 `make -n` 未传任何 Live 诊断开关，因该目标是条件规则，提示 `No rule to make target …/live/ext4_probe.obj`，未执行编译；实际运行按上述条件指定。完整对象构建日志 SHA-256 `e05ec57be7668f6bf8d2c4f4929a15d36992a786c350870a93cc470f43e151e4`。
- `host.sh` 仅在测试副本中引入 `budget.rs` 和访问私有 `capture` 的包装，原有函数不改。Rust 宿主 O2 + 溢出/调试检查配 GCC O2 + UBSan 的 C 摘要适配器；另一档 Rust Oz（附带编译 `os_installed_login_files`、`os_vfs_ext4_data`，不调用登录）配 Clang Oz。C 摘要为原项目 reader 与 BearSSL。未构造部署记录。所有输入仅为内存中的少量合成元数据，未提供的块共用一张全零页，无文件内容、磁盘映像或设备访问。
- 首轮仅测试工具链接失败：`undefined reference to __ubsan_handle_pointer_overflow_abort` 等，因 `-lubsan` 在 C 对象前，初轮未运行测试。调整至对象后并保留 UBSan 重跑。初轮日志 SHA-256 `b1056044ef897a7d5f7602d67ed8697f5d1adfa8f7a6e730cff504c8baacab0f`，重跑完整日志 SHA-256 `bf4da62066f2da9921510e3d58844906354f11c66d19b9415b6d576eb83e6ba3`。
- 结果：基线和候选各两档，4 轮各 `3 passed; 0 failed`。每轮相同的 68 个元数据配置（共 272 配置次，不是 272 种不同测试）。
  - 30 个容量配置：ROOT_A、ROOT_B、独立 HOME 各自覆盖 511、512、513 的顺序分配、含最后一位的稀疏分配、不同 inode 表密度的最小布局，另验 8192 inode。511/512 的 `pin` 返回全量且准确的块号，逐项读取、`confirm`、封存后 `anchors` 均通过。基线超限时先借位图，`pin` 最终拒绝，而独立 HOME 探测仍可成功。候选 513 及 8192 inode 时在 0、可选同类卷首块、1、4 后即返回 `TooSmall`，未借块 2 或目录。ROOT 合成目录没有 `/bin`，未超限的系统文件捕获按预期为 `NotFound`，不是成功读取清单。普通探测的非空根和空 HOME 原规则不变。
  - 30 个计数/位图配置：低报、高报、超级块与组描述符不符、固定前缀空洞、根块未分配、卷尾填充异常和 8192 inode 不可能的 512/516 申报。低报 512、实有 513 仍在位图被拒；高报 513、实有 512 由原位图错误变为先报超限。无效根块即使单独 `pin` 的分配数正确，仍由目录检查拒绝。错误的探测输出清零。
  - 8 个身份与 I/O 范围配置：错误 UUID、同类卷重号、0/1/4/2 号借块失败，另核对 ROOT 下非空 `/home` 在 A 可见、B 拒绝。超限时对第 2 块的后续故障不再发起读取；先前的 UUID、组和根 inode 检查保持在守卫之前。

## 集成复核

- 主仓提交 `9c73c1e1a3c8a172056a5ca79227fa79d3806352`，已确认 main 指向同一候选树。独立重跑同一宿主脚本，四轮均 3/3 通过；完整日志 SHA-256 `fb083ffa72c2eb9684f62552a8e80e27e6421053218444893c9e9e09fb4e8be2`。
- 集成侧基线与候选默认 `make all check` 均通过，默认 EFI/BIOS 及构建夹具产物字节一致；日志 SHA-256 分别为 `901a6219c3fe25ec030f4c6f5c4acf1342bc4eed5426b9d8bb15645a3e1f9a84` 与 `b242cfff23709a1a40093b180ff6911fd4715a4ada8d2bece9bc0a2a399531c3`。额外用显式部署配置链接未封存模板：646144 字节，SHA-256 `7b9a4ee553acd50a7a0d7592ae2d7e9163a5c38a947ca397d96999267e776783`，`.mrdroot` 逻辑 256 字节和原始 512 字节均为零；构建日志 SHA-256 `18281f1e92b0dbb63ef0d946029f03378e90a5819972ed46dac3e598d6031fff`。未运行部署来宾；不重复将上一提交的默认启动测试算在本批。
