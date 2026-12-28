# 3A-3：同盘布局 B 离线 UEFI 普通文件制备与复核

2026-12-28。基线 `69e8f31c2b20762f929a0fff405c08ea97fa04b0`，实测候选树 `fc3c2c5fa9bca52babca417b569d9f0776300c1e`。环境：Linux x86-64 非 root 私有容器，Rust 1.85.1、GCC 14.2 + UBSan、Clang/LLD 19.1.7、Python 3.13.5、GNU objcopy 2.44、e2fsprogs 1.47.2、dosfstools 4.2、mtools 4.0.48。仅宿主普通文件和纯文本；没有设备、挂载、QEMU、真机、界面或截图。未接触实际计划、凭据、部署记录、封装件或用户资料。**不验证真实严格输入的成功路径、固件引导、根交接、服务、登录或 HOME 写入。** 不改变路线图勾选状态。

## 复核条件

专用工作目录内，`base-src/` 为干净基线，`src/` 为候选，`suite/` 放本目录的测试文件。两棵树使用相同可信工具链、同一源码固定并校验的构建脚本，按主仓要求配置 RUSTC 和 PATH。`E2FS_PREFIX` 为已校验的独立 Debian e2fsprogs 解包根目录，含 `usr/sbin`、`usr/lib/x86_64-linux-gnu` 与 `etc/mke2fs.conf`。样本仅在新的临时目录生成，使用后删除，预留充足临时空间。

```sh
export SOURCE_DATE_EPOCH=1798050328
bash suite/matrix.sh
python3 suite/test.py src "$E2FS_PREFIX"
```

- `matrix.sh` 构建实际主仓工具，**不修改系统工具检查**。`cli.py` 仅用字面量 COUNT、HASH 和空标准输入检查拒绝，不提供有效凭据。主仓 `make check` 的 QEMU 参数测试为单元测试，不是启动。
- `test.py` 从候选源码取参数解析器，在私有测试副本中单独把宿主格式化器路径、库位置和所有者检查适配至上述非 root 解包，并在副本内注入正常 I/O 失败和目录冲突。测试从制备层开始，不调用签发、计划、PE、ELF 或清单核验流程；正式接收工具的检查没有放宽。旧、新 GPT 库仅在对照测试中同时链接，旧库同名 C 符号在临时 rlib 内重命名。新 GPT、ext4 读端与 UEFI 编码器直接按候选源码编译。
- 样本使用独立合成 ID，EFI 路径下为普通文本，不是 PE。最小 ROOT 仅有 `/sample.txt`、`/root` 和 `/home`。另在私有测试副本中单独调用固定路径制备函数：每个文件只装不同编号的文本，清单位置为 1680 个 `~` 字符，不是 MRDSYS，未执行任何样本。以上不构成审批材料，也不是生产入口的成功验收。
- `scan.rs` 对完整 B 样本调用主仓 GPT 扫描器。`build-readers.sh` 在临时源码副本的 ext4 模块内加 `layout.rs` 测试入口，只读借用同一普通文件中对应分区的块；另卷只供重复 UUID 复核读取第 0 块。未构造部署计划或挂载权限。

## 真实工具构建和拒绝

全量日志 SHA-256 `9e56e965e6de870a2e81f2dedeb32446f262ac6a10daf6c23c668a983622a13a`，结论 `PASS matrix`。

- `INSTALLED_COMMAND=0/1` 分别构建基线关档和候选 `INSTALLED_ROOT_IMAGE=0 → 1 → 0`。每个对应档的部署模板、通用工具都与基线逐字节一致，关档及回切后的严格工具亦然。只改变显式开启镜像支持的严格工具；命令档 0/1 开启时 SHA-256 分别为 `ff6053404cb143cb49b4de361aca633e4937d0f205cbede1eae394f73cb3e6a1`、`314c14c3f1001801e382873de35702421366e2ffefe3be16b0149ffaf3f37bd8`。
- 命令档 0/1 各对候选开档严格工具、基线关档严格工具、通用工具调用 146 次，共 876 次无有效输入的拒绝。包含参数缺漏或多余、非法格式、几何及选项组合。全部退出 1、无标准输出、无文件残留。此为调用次数，不是 876 种业务场景。
- 两树 `make -j3 REPRODUCIBLE=1 all check` 各 5 个宿主程序、23 个 Python 测试通过；默认 BOOTX64.EFI、early.img、meridian-bios.img、virtio-test.img 均逐字节一致。
- 相对基线补丁应用检查和空白检查通过。新增主题章节与相关 A/B 链接、代码围栏和几何算式核对通过，检查日志 SHA-256 `82debb9c29ff7ab9478a92e024061e04f85217ab8792bd658e4e1910ea4281d5`。

## 中间结果

- 首次私有对照程序合链失败：`multiple definition of os_partuuid_scan_v1`。测试内旧新两份 rlib 导出了同一名称；仅在测试旧库重命名后复测，无生产代码变化。失败日志 SHA-256 `69874f9efce4b37ee0c7860ee954d947a9f1a9f5df17117bd74dbcffd7a8a55f`。
- 两档制备层及外部工具检查先通过，日志 SHA-256 `24868b1569f55166356355e33edb2b162da71ad596f485848f47f167f37841b0`。补充主仓 GPT 扫描器和内核只读 ext4 角色检查后两档再通过，日志 SHA-256 `3c17734384f232866096f583c15ed6085377c5959e49bf62fa39dfecc900257f`。

## 最终宿主专项

Rust 2 与 z 均启用溢出检查；另对内核读端分别用 GCC + UBSan 和 Clang -Oz 编译 C 支持。以下为每档观察范围。

- A 的参数拒绝或非匹配 41、标识拒绝 22；B 分别 53、39。B 完整检查六项 ID 的 15 个相互重复位置组合，以及每项的零、全 FF 和两种类型 GUID。两档各拒绝一次 A/B 预期不符，各检查 7 个 EFI 文本长度边界。
- B 预检及暂存错误 12 项：无底层挂载点、申报底层有子项、已有目标、已有暂存目录、ROOT UUID 与读回不符、发布前再遇同名目标、短读、同步失败、无关文件导致清理失败、实际底层隐藏目录非空、实际 HOME 非空、HOME UUID 不一致。关键结果 `File exists`、`failed to fill whole buffer`、`Directory not empty`、`filesystem does not match its expected contents and deployment profile`。未覆盖同名对象，未发布错误卷，清理或同步失败撤回本次发布。另 7 项 GPT/EFI 检查、5 项文件系统检查、5 项来源卷组合或长度异常均拒绝。裸 ROOT、A 和 B 各只发布一个 0400 单链接文件，重复调用不覆盖。
- 使用相同 ROOT 和相同惰性正文，新旧 A 的 134217728 字节完整一致。B 的 201326592 字节独立核对保护 MBR、主备头（CRC a74e4201 / 2e50d3f2）、两份同表（CRC df5eee0d）、空隙和标识。三项分别为 ESP 2048–129023、ROOT 129024–260095、HOME 260096–391167。主仓 GPT 扫描器 7 次、35 次元数据读取；三项按 PARTUUID 单独唯一命中；磁盘 GUID 和两卷 FS UUID 作为 PARTUUID 均 Missing 且输出清零。
- mtools 在整盘上取回唯一文件；`fsck.fat -n` 通过，小文本 ESP 为 `3 files, 5/124896 clusters`，SHA-256 `f8425cf069f51c7d47394d6860da164c849ac9d50150d1d7dda3cd3d4ff05205`。另在 B 实测 33554432 字节文本，逐字节取回，核对两份 FAT、65536 个正文簇、EOC、下一空簇和 FSInfo。最大文本 SHA-256 `222e41b012c0d9c602d883f191a93deffde866f0b360c8263ce2ef2801f47f40`。
- `e2fsck -fn` 和 `debugfs` 分别复核提取后的 ROOT、HOME 和单独 ROOT。最小 ROOT 264 块、HOME 261 块，底层 `/home` 与 HOME 卷根各自只有点项。主仓 ext4 读端另在整盘上完成探测、预算、按位图固定与逐块再读、角色目录和 UUID 检查。A 不读其他卷，B 的 ROOT 和 HOME 分别读取另一卷超级块 7 和 5 次；让下一次对方读取返回 I/O 缺失，各自拒绝角色复核。这里验证的是读取器，不是挂载发布或登录行为。
- 固定路径另测：Rust 2 未启用命令档，19 个 ROOT 节点、279 个已用块；Rust z 临时制备模块启用命令档，20 个节点、280 个块。两者独立 HOME 均 261 块且为空。固定位置下每个普通文本逐一取回；既有裸 ROOT 同名哨兵保持不变。各拒绝单交 B 的 ROOT、B 配 A 几何、A 配 B 几何、少一项和多一项。固定路径样本整盘 SHA-256 分别为 `6cb4cd543b72c21cd4f3d02d769f8635a2f017c5abd15bdf88f1a42cc4469bec`、`41e0cd65770b68727270851ab98ba3d4355a272a3b4aee07c17abdfb6389a458`。独立格式化的 ext4 元数据并不要求跨次生成相同；只读核对前后单个样本未变。

最终完整日志 SHA-256 `7c75c07c2f91aaf6d1e4438f7e2748f9bf527fcf0eea69046837112fb34f7cb5`，结论 `PASS host files only; actual deployment inputs never used.` 无真实来宾或生产介质结论。

## 集成独立复核

候选树已作为主仓 `0c3b1116d44f83c38aba7e80b0f5bee5d9a0fd0d` 推送并核对。独立干净检出按补丁重放，两档重新制作 A/B、验证相同输入的 A 逐字节不变、B 两卷精确读回、32 MiB 合成载荷和值/失败清理均通过；完整日志 SHA-256 `404da37a6c364c740da523d4e12226147bd350c8a00aa4e28d7f689445502607`。另单独重复普通和前台两组 19/20 固定路径（仅惰性文本，无真实清单），两档均通过；独立日志 `b8ddfd18f2e2cbc8839eb10f730fbef39b3e339b673dd93e1f12f1f1e2951d35`。
