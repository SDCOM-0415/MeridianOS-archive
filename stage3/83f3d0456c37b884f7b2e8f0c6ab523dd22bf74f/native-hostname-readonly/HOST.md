# 3A-4 · 固定 Shell 查询本次只读根的主机名

**宿主源码与构建验证，不是已安装系统登录或整阶段验收。**

- 日期：2026-12-27 UTC。交付主仓提交 `83f3d0456c37b884f7b2e8f0c6ab523dd22bf74f`。基线 146186455636da75510cf367917a114aceaf9cee（树 fb85b8814f9973b64cffcb348148faff4d87789d）；验证的候选树 4a220c9e2f78cecc871de88e0ccc2db82d96e764。
- 环境：独立 Linux x86-64 容器，Rust 1.85.1，Clang/LLD 19，GCC 14.2。未运行 QEMU，不涉及虚拟化加速；无来宾屏幕与截图。没有使用真实账户、凭据、部署批准或目标进程。
- 结论：仅显式开启的配套部署模板和程序支持这一查询；未改变现有启动权限、终端授权或默认构建。未验证实际登录、用户态硬件调用、真实挂载与登录的组合、终端显示或跨重启。

## 构建复核

基线和候选分别使用独立目录及仓库固定工具；make -j2，VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328。

1. `make all build/live/BOOTX64.EFI installed-root-base check native-shell native-mrdsh native-mrdsh-command native-mrdsh-output native-mrdsh-ipc sdk-dist`；另测 `make INSTALLED_DEFAULTS=1 installed-root-base` 和下述四种关闭查询的 `installed-root-base`。5 个宿主程序及 23 项 Python 测试通过。EFI、Live、BIOS、early、模板、Shell 对象和原 ELF 等合计 15 项 SHA-256 等于基线。
2. 共用 `PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1 INSTALLED_DEFAULTS=1`。标准流档不加其他参数；程序档加 `INSTALLED_COMMAND=1`；输出档再加 `INSTALLED_AUTHORITY=1 INSTALLED_OUTPUT=1`；IPC 档在输出档再加 `INSTALLED_COMMAND_IPC=1`。四档各加 `INSTALLED_HOSTNAME=1` 构建 `installed-root-programs`。各档的原 Shell 摘要仍与基线一致。`readelf -lW` 与 `nm -u`：新 ELF 各有 R、R E、RW 三个 LOAD 段，无未解析符号。
3. `make -n installed-root-base` 对非 0/1 开关、仅开查询、仅开查询与默认配置、完整会话档缺默认配置这四种组合均明确拒绝。`make sdk-dist` 17 项中仅原生 C/Rust 定义和使用说明变化。新增七处本地文档链接、代码围栏与 `git diff --check` 通过。

| 档位 | Shell 字节 | 模板字节 | Shell SHA-256 |
| --- | ---: | ---: | --- |
| 标准流 | 16384 | 635904 | 4d24fbe58c392e77dda290313f273caeb7791099e47540992f2969bc9f34191c |
| 程序 | 16384 | 653824 | f8354eacc1497d18482dfd6e5d631e2160a408323939b7c3803b069648c02faa |
| 输出 | 20480 | 684544 | e0a5338b09903622585af9bf295e68bbcdcd80b9be3d642158c30c5946a07f0b |
| IPC | 20480 | 690176 | 42a302937b7270b6c63cc669c76d32e7774620b26769e6438649aa99330150b5 |

## 宿主测试和关键结果

以下是仓外宿主夹具的实际复跑命令形式。`QA` 是只含测试源码的目录，不是主仓自带目标；`D/src` 是原始基线，另从候选目录执行。夹具本身没有在此发布。

```sh
bash "$QA/compile.sh" "$D/host"
python3 "$QA/blocks.py" "$D/src" "$PWD"
python3 "$QA/checks.py" "$D"
```

- 源码编译：GCC `-O2 -fsanitize=undefined -fno-sanitize-recover=all`、Clang `-Oz`，C17；Rust `--edition=2021 -D warnings -C panic=abort`。对照 SDK 和仓内已知组合档，未发现旧操作使用 11 或 INFO 位 11；状态 11 TIMEOUT 和启动块下限 11 与操作号互不相干。关闭档和基线对全部八个序号均为 UNKNOWN、结果零；新客户端无声明位则按不可用处理。
- C17、C++17、Rust 检查类型与编号。用同样的固定测试整数，对照原格式化片段、实际 SDK start_pack 与内核 os_native_prepare_v1。原 24/46/46/90 B 启动块和含头 88/110/110/154 B 记录一致。基线、关闭、开启 × GCC/Clang 各四记录串接 SHA-256 均为 `9c860e26fbba163acd414ba65de3b62b0bc46ff46f0cabe1e1a6487f3fd9ea17`。不执行启动交接。
- 按值输入采用测试用的配置文本与可失效视图；编译真实配置解析、`os_boot_defaults_v1`、名称取值、D-028 编解码、Shell 入口、解析与循环。宿主回调连接上述局部逻辑，不运行目标 ELF。两个编译器 × 四种客户端档 × 309 例，共 **2472 例通过**。正常输出名称和 LF。缺值、旧版、无声明位、环境与参数、1–63 B、无 NUL、大小写、连字符、非零尾部、任一分片中止与短写均按预期。取全并验证后才写 stdout；取值中断或格式无效时，名称写入 0 次。
- 普通 PTY 单元：实际 `mapped → attempt → current` 和监督排空 `os_process_session_pty_output_v1 → refresh`，搭配无真实主体的本地记录、测试视图源与固定数据复制适配器，未编入已安装会话。两种编译器 × 视图撤下/代次变化 × 写入优先/排空优先共 **8 例通过**。先交付有效的 9 字节，再排队 9 字节；失效后不再进入写复制、未交付队列不再排空。已在有效期交付并显示的字符不能追溯撤回；不宣称整行原子显示。
- **仅作源码核对**：真正部署时，固定 Shell 身份不是由 `-i`、argv 或环境决定。查询、PTY 写入/重试和监督排空依赖原会话；已安装的 `Source::matches → ready_login → os_installed_storage_mounts_v1` 在原始挂载失效时不成立。此链未在实际登录中验证。只表示本次启动核对的只读名称，不是动态系统设置。

```text
CLIENT PASS cases=309 incomplete=0..7 no_partial_output=1
PTY PASS pty-write-unbind prior=9 queued=9 extra_writes=0 drain=0
PTY PASS pty-drain-stale prior=9 queued=9 extra_writes=0 drain=0
```

## 试验修正与证据边界

先前试验修改预检提示造成关闭档模板不同，已撤回并复测。早期测试还遇到环境缺 mke2fs、拒绝日志序号、重复声明、EOF 关闭预期、LOAD 段数预期等夹具问题。环境重启后旧临时目录与日志丢失，未把此前的介质实验计入本次结果。以上统计和摘要仅采用重建候选后的独立复测；没有重新制备真实介质或观测读盘次数。

- 8 份测试源码的 SHA-256 清单摘要：`635f8b8b08a50d236ef79ec91978ea54b94a53b8365117bd82a0fb7f326c5f17`。
- 22 份复测日志，按文件名 LC_ALL=C 排序串接的 SHA-256：`167d589a94b5aeea6d5a4247131cf240b0a25e483576b40abb5b735531ee37f6`；逐文件 SHA-256 清单摘要：`2a5c14e370abead10a2eed7b4e98974459839067842a01ce46d4f6ee4f59876c`。
主代理另从交付源码树以标准流档执行 `INSTALLED_DEFAULTS=1 INSTALLED_HOSTNAME=1 installed-root-programs check`。未封装 PE 635904 B，SHA-256 `693be46edda7638a30c5d3901bfd7110d2e1dbd980db4e2ec1313405ee64ad6b`；5 个宿主检查与 23 个 Python 用例通过。全量日志 SHA-256 `647d4971a789f6244bb6068bb31b0511d202b933819d76e849219ee6d01eee07`。未运行来宾。
