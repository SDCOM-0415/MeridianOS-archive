# 独立 HOME 只读受信启动分支：宿主与交叉验证

北京时间 2027-01-03，主仓 `b438e158ddca0a306e44299e406c0d10c0147bc2`，Git 树 `2fede64f703546f23ebfe1397f8e0814130b6fe6`。在原双源启用与设备保管流程之后，显式分卷档只走新 ROOT 封存/HOME 身份观察，退役后停止。无默认核准库、无从磁盘推导核准的回退、无挂载发布与写事务。成功退出观察前销毁原封存、释放 HOME / ROOT 守卫及保管方，再检查准入是否退役；传输窗口出错时可提前撤销队列准入，但已持物理锁仍由原守卫释放。

- 宿主在非特权 Linux，Rust 1.85.1，使用[前一批无凭据的合成 ROOT_B/HOME 文件页](../../ed533e2a091e13dd6cd49d516c398b361ebc1e9c/split-home-identity-host/RESULTS.md)。两份独立测试输入各用不同 fixture 条件，驱动、物理锁与撤销信号由宿主模拟，走生产 Rust Admission/Controller/Observation 逻辑；SHA-256 链接标准 OpenSSL。两档 O0/O2 各 17，**34/34**。正常和合法初始反序都通过；来源缺失、两个计划不符、驱动拒绝、部署来源后续缺失、签发的 stamp 不符、第二锁缺失、GPT 或 D-029 失配、HOME UUID/短读/坏校验、读中撤销、最终撤销与终查失败都拒绝。所有初始无来源/计划失配例 0 设备读取，两次入口请求不能复用。已开始准入只消耗一次；终结调用可能幂等重复，不提前丢锁。宿主正常 ROOT 1017 页、HOME 4 页，按 C 原 GPT 口径模拟最高 446/512 次/窗口，**不是来宾结果**。
- `make all check` 通过（23 Python 及项目检查）。正式 C 专用入口、记录读取与 Virtio 源分别在旧档及新档编译成 UEFI COFF；旧入口只引用 `os_boot_pair_review_v1`，新入口只引用 `os_boot_pair_split_identity_v1`。Rust 分卷与测试来源交叉编译，只定义新符号；旧 Rust 双源 provider 重编通过。这里只验证对象、符号和宿主协作，没有完整 PE 来宾验收。新分卷缺必要宏或两份源不能构建；无独立来源的旧入口可编译，但用不含任何磁盘后端的宿主调用验证拒绝两次。
- 负编译如实保留：分卷 Rust 缺双源宏、缺独立库、C 缺配套配置均拒绝。开发预试有模块归属路径与宿主测试 helper 引用错误，修正后通过。安全审查确认新、旧路径不误接，不增加权限；文档说明驱动先撤销与物理锁保持的区别。

```text
good result=closed success reads=[1017, 4] peak_charged=446 admissions=1 closed=1
no-custody result=pair custody unavailable reads=[0, 0] peak_charged=0 admissions=0 closed=0
no-enrollment-site result=pair enrollment unavailable reads=[0, 0] peak_charged=0 admissions=1 closed=1
late-withdrawal result=pair verification rejected reads=[1017, 4] peak_charged=446 admissions=1 closed=1
```

宿主复现：在独立测试目录复制同附件，按上批合成制备脚本生成 `root.ext4`、`home.ext4` 与合成 `development-record.v1`，设置 `MERIDIAN_SRC` 为此提交的源码，Rust 与宿主 libcrypto 可用，执行 `bash matrix.sh`。测试的两个 source 文件**只是宿主夹具**，不能链接到可启动部署产物、替代授权或声称真实保管方。

未提供可用于实际双固件的独立部署来源与设备保管方，未启动 QEMU，无来宾截图。未验证挂载、登录、会话、写入或 HOME 冷启动读回，与历史首读超时根因是不同边界。

## 完整日志 SHA-256

```text
73fbef3d4e8125e91db0cd69e5b304ed767f0fa2ca0b2b5588ceb5604ca54c22  host.log
ea66cf9690b0a883e2615f31fd93dc4f746241e19a1c30a27e6307b88585c788  build.log
5ad82f02afd88ba11a49d9eda9b5141a751a882a8f0de54b7be1542de6b403cd  c-build.log
fa32f3ae5d2a87c06e69ba45a6c33d5191ec41a2dd38d008a650508da1c8be26  mixed-c.log
e3cc3d6037d00c045c16071d55cd8481bece5a7b6a57da8b45e5ab62bfbab65e  deny-no-source.log
49e125dd15463ecfb8eef413bd278dff8bc4085de42c6a8b2c580554bb996edf  deny-no-libs.log
ec42a3c9cf23e748efd1263cc3f8e0f4688b2542de96d179085ff17edc624f1b  legacy.log
37d924421e1b3b762e3d124c12c8042a298744b874dfdfbc3e04e3f251f9d99a  make-all-check.log
```
