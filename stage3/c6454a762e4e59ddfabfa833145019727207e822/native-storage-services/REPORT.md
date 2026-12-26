# 原生 mountd 与 deviced 的独立程序验收

主仓提交 `c6454a762e4e59ddfabfa833145019727207e822`。

### 宿主：mountd 与 deviced 的独立静态程序和拒绝边界

2026-12-26 UTC。主仓基线 `6ff04818aaa819b570d00d681b3f9a0b54c74ba2`，本项干净回放树 `c6c623374526be7d7a209d5be4760fd04bf2ad3f`。Linux x86-64 独立容器，GNU Make 4.4.1、Clang/LLD 19.1.7、Rust 1.85.1、GCC 14.2、GNU readelf 2.44。**仅宿主。** 没有在宿主运行目标 ELF，没有在来宾启动服务；无 QEMU、硬件加速、真盘、截图或路线图勾选。

- 干净检出应用候选，核对 `git write-tree`、`git diff --cached --check` 和 13 个文档链接。依次执行 `make -j4 native-mountd`、`make -j4 native-deviced`、`make -j4 native-storage-services`，再以另一空 BUILD 执行 `make -j4 native-storage-services native-init`。两程序逐字节复现，模式 0444；init 仍为 `91af6ffea46f6075530e36d843b716640e7d6c8a287bafcf544b39c2a750cda0`。本项树上 `make -n all` 和 `make -n installed-root-base` 无新增服务依赖（只检查命令计划）。
- `readelf -W -h -l` 和实际 Rust `os_early_elf_plan_v1` 通过：x86-64 ET_EXEC，入口 `0x8000001000`，两个 PT_LOAD 共两页，仅 R、RX，无节表。各自少一个尾字节时规划拒绝。mountd 7,476 B，SHA-256 `a9fb656dff7f5f7fab1dfbc19253602156a8735696a2539f9a724aabc2e56ea3`；deviced 7,293 B，SHA-256 `4dfe3c94e7d21f6e1c25dfce782c67e38fefe4826573d1bd9aff305fc9afba1a`。
- 外置宿主契约检查：`ASAN_OPTIONS=detect_leaks=0 bash host/test.sh <空输出路径>`。分别链接服务 C 核心、真实 init.c、SDK 的 start_data/start_pack/bytes 及 Rust 的 native_abi、early_elf；Rust `--edition=2021 -D warnings -C panic=abort -C opt-level=2 -C no-redzone=yes`，C17 GCC `-O2 -fsanitize=address,undefined -fno-sanitize-recover=all -fno-omit-frame-pointer -no-pie` 和 Clang `-Oz`，均 `-Wall -Wextra -Werror`。每套 mountd 809 例、deviced 550 例，真实 ABI 编解码器分别核对 41,167、25,027 次服务请求及答复。检查 A/B 布局、绑定缺失、句柄冲突、非预期启动数据、代次与路由变化、只读能力和设备清单、逐字节变动、全部短读上限、截断、时钟倒退与饱和、超时、撤销、停止及失败。每个角色仅在显式提供**模拟**绑定时才测观察、通知和停止协议；不证明内核授予或送达。
- 真实 init.c 生成参数和继承表，由宿主传输替身模拟 SPAWN 和通道。按当前汇编入口传空查询绑定，两个子程序均返回 5，不读取查询、不发送就绪。单测 deviced 时前置的 mountd 回执仅由测试替身提供。两条拒绝链均令 init 拒绝继续，不报上级就绪、不启动登录。
- `bash host/view.sh <空输出路径> <只读普通文件样本目录>`：GCC `-O2 -fsanitize=undefined -fno-sanitize-recover=all` 与 Clang `-O2` 分别链接实际 GPT、ext4、系统文件核对、模块表及 VFS，A/B × 两角色 × 两编译器共 8 次。复用只读部署样本（程序槽为惰性文本），64 MiB 人工 GPT 文件，O_RDONLY，不挂载到宿主。真实命名空间枚举得到根目录 9 项，A 的 /home 1 项、B 为 3 项；本轮两个目录合计分别读 216、300 个 4 KiB 页。空绑定零查询；之后仅在宿主模型中提供传输、几何、角色、权限和代次，以实测目录、清单与分区数据驱动核对。第二次查询时模拟库存不可用，真实 VFS 返回 IO 并撤销视图，服务模型退出，不再通知。两文件前后 SHA-256 一致：A `3fd5f38408240ad9860ca6cd7a547cf2322f9bd366c47fad452bfddd4fac8f71`，B `2dfbb50e730db0162e298e94c0064ff7425313565cd554473f0a5a79703efb66`。不是热插拔、真实设备可用性或内核代次发布测试。
- 调试记录：首次 GCC 运行在 LeakSanitizer 结束环节报 `LeakSanitizer has encountered a fatal error`，该轮失败；保留 ASan 和 UBSan，显式关闭不支持的泄漏检测重跑，泄漏检测未验证。初版每套 808/548 例与 A/B 文件模型通过；随后补充采样后控制期限溢出和 GPT 最小容量下限，重新干净构建并复测。未验证真实内核服务映像和通道授权、专用查询提供者、真实挂载代次、用户进程执行、登录或持久化。

关键宿主输出（两种编译器一致）：

```text
ELF_PLAN /sbin/mountd bytes=7476 entry=0x8000001000 loads=2 pages=2 R=568 RX=3380
ELF_PLAN /sbin/deviced bytes=7293 entry=0x8000001000 loads=2 pages=2 R=568 RX=3197
INIT_HOST refused=/sbin/mountd launch_attempts=1 init_ready=0 login=0 drained=1
INIT_HOST refused=/sbin/deviced launch_attempts=2 init_ready=0 login=0 drained=2
FILE_FIXTURE layout=A GPT=1/1 VFS entries /=9 /home=1 read_pages=216 writes=0 synthetic_grants_generations_geometry=1
FILE_FIXTURE layout=B GPT=2/2 VFS entries /=9 /home=3 read_pages=300 writes=0 synthetic_grants_generations_geometry=1
```

原始日志 SHA-256（仅摘要，初版和最终版的只读文件模型输出相同）：

```text
60ef1aedaf6f4a20d93009f36ac166f98f77588850c20d537756d3df9807dd63  env.log
ec26b59087edb304ace48e59a06ce9a15fbacf48c43999e1e614e73ff91a78b2  first-build.log
de869f193b8b07bc875e11321021b6e4be00a1b4f5296bd1459b99be255823b0  first-host.log
8c73027d79eee834c03f54b71981edbb8e13f1c9b4cf25707b7ab01e4497d13b  second-host.log
baf2d89267dc6ba4bc7db8ff08f191d5b2df797f97a87d2488e8777a1cf3026a  first-view.log
900507c38e30deef4842c5a300b1871e592005ca29b97f5905e6bf13a3e96420  final-build.log
982a62ebbcf5b7ad976f86cdb1380ebdd92fa616f885d573bcda1b31329619a9  clean.log
e16134bb0a63fa418e450afd320cbcf472304e2e2a2c8b36ad4ea8c52519e74c  plan-all.log
38e62b8693e629f094e0afef8528fa7fc667ced5889c245e97a7115a9a63d004  plan-installed.log
baf2d89267dc6ba4bc7db8ff08f191d5b2df797f97a87d2488e8777a1cf3026a  clean-view.log
```

## 最终组合树独立复验

在上一批 ext4 日志只读检查后的树 433b72ba2dea1d3000626328ac26283492927b49 原样重放服务补丁，得到最终树 d2efc5c54cf15d9953e1792d676c2dadb4f12f1d。独立构建、真实 ELF 规划器和两种宿主编译器的启动协议检查通过，两份静态 ELF 摘要不变；完整日志 SHA-256 cb22f3834bb26f569a36dd3cae664eb848bacf09a6826710419aee1b9e8c86b7。宿主只读文件模型最初因夹具没有从构建环境供给新预检所需的已编译 init 摘要而未编译（日志 ade5e96de5b7568479d67f9a2957d747dbccea533fd554c6f3db19f981a45eeb）；从本轮真实构建的 native-init 获取一致摘要后，GCC 与 Clang 各覆盖两个角色和 A/B，全部通过，根 9 项、HOME 各 1/3 项，前后人工文件摘要一致（日志 baf2d89267dc6ba4bc7db8ff08f191d5b2df797f97a87d2488e8777a1cf3026a）。未发真实服务就绪，也未运行目标或来宾。
