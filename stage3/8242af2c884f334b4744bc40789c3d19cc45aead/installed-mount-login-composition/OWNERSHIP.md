# 核验线程：私有任务号的登记、退出交付和排空

2026-12-27，Linux x86-64 云端宿主。Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2。正式主仓基线 `f28e665e26c7f89f30cbce1398c5ca2494ab5437`，直接前置为未合入的登录候选 `ab62c828617180ca2aa290c0c0d371baa7bea7de`。**本批仅对私有候选做离线改动和宿主故障模型检查；没有实际任务、用户、批准、密码校验、会话或来宾。** 不涉及固件、截图或加速方式。

## 对照与改动

独立副本从正式基线回放前置差异，核对树后仅改 `src/kernel/installed_login/verifier.rs`、`src/kernel/installed_login.rs` 和 `docs/installed-login.md`。增量 `ownership.patch` SHA-256 `d4ba26847f9fbe0241c204f5cd8a7f01f8c1b530beaa415bbb26a3cbfd60640e`，相对正式基线的私有组合差异 `54c56b91554816e9b6a3f7ed0f2244a0d1568d1b3c20a550204119fd9c9e33f7`；独立索引 `git read-tree`、`git apply --cached`、`git diff --cached --check`、`git write-tree` 核对树 `e21e23ce0eb7c882a5090de8adf8b92132263719`。前置交付保持不变。未改调度器、ABI、设备、授权条件、密码算法或用户程序。

- 旧实现把未取得保护和没有待取消对象都表示为同一个空结果。宿主强制保护失效时，模型曾观察到回收已完成但仍保留任务号，或排空返回但未停用、未回收。这是人为注入内部调度故障的结果，不是已观察到的来宾故障。
- 非阻塞创建和任务号写回放在同一保护内；不把借用或栈指针交给工作线程。等待回收仍在保护之外。退出交付、成功回收后的状态更新，以及停机撤销与快照必须确认取得保护。不再把内部所有权破坏当作成功；沿用内部 `os_panic` 停机策略，**不是容错恢复**。非控制台调用、正常未批准预检、未到期的非阻塞等待不走此内部故障分支。
- 两档部署对象均检查 `objdump -dr`：创建返回值在下一次调用前已经写入常驻状态。`nm -u` 未出现受保护记录读取符号；无批准预检的唯一正常返回为 false。只作静态核对，不能推出真实任务曾启动、退出或回收。

## 命令和结果

在独立副本运行宿主辅助命令，测试代码仅追加于宿主副本，不入产品树。Rust `--test --cfg os_installed_login -Copt-level=2` 及 `z`，`-Dwarnings -Cdebug-assertions=yes -Coverflow-checks=yes`。每个内部故障在独立宿主进程运行；测试专用 `os_panic` 只按固定错误类别退出。

- `bash h/owner-test`：每档 100 个私有槽位场景。不可能成为有效输入的非 ASCII 内存标记、无效任务号、无策略和无请求；仅建模失败返回，绝不模拟核验通过。覆盖撤销前后、重复排空、等待中才交付退出、0/1/3/7 次超时后再等。每档 364 次模拟 join，其中 264 次超时，100 次回收，保护进出 1080/1080，末深度 0。每档另有 14 个故障：获取或释放保护失败、重入、任务号变化、非法/占用/无限等待超时等均触发相应内部不变量。没有执行内核线程。
- `bash h/diff-test`：每档新旧各 6 个同条件比较，4 个内部故障在旧版出现静默返回，新版均命中守卫故障；正常回收及正常排空两项均不变。模型退出 71 仅表示守卫不变量，非系统 ABI 状态。
- `bash h/noauth-final`：两档 × 100/0 Hz × 12 个独立进程，共 48 个用例，各 32 轮无批准预检、空查询和重复排空。入口只记录登记顺序，不保留提供方；所有用例零授权、零线程，守卫合计 6964/6964，末深度 0。
- `bash h/broker-test` 与 `bash h/client-test` 复跑上一批：Rust 两档各 617 个终端/关闭/空白编辑器用例；真实部署版客户端对象与宿主传输模型在 GCC O2+UBSan（仅 C 边界）、Clang Oz 各 77 个用例。无凭据读入、无实际兑换。
- 首轮比较脚本误把 `HEAD` 放在路径分隔符后，产生空差异并被 `cmp` 拒绝，改为 `git diff --full-index --binary HEAD --` 后复核一致。首轮空授权模型 24 个 O2 用例通过后，Oz 链接因保留了未提供的熵源引用而失败；仅在宿主补上被调用就立即退出失败的断言，不提供熵，48 个用例复跑通过。以上调试均未修改产品代码。

```text
before: case=1 returned=true retired=false owner_marker=true reclaimed=1
before: case=3 returned=true retired=true owner_marker=true reclaimed=0
after:  case=1 rc=71 expected=71
after:  case=3 rc=71 expected=71
slot_model cases=100 timeout=264 released=100 completion_during_drain=4 joins=364 guards=1080/1080 depth=0 grants=0 real_tasks=0
```

### 未签封交叉构建

```sh
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 SERVICE_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_SESSIONS=1 \
  NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 INSTALLED_AUTHORITY=1 \
  PROTECTED_CONSOLE=1 INSTALLED_LOGIN_FILES=1 INSTALLED_PS2=1 TRUST_RDSEED=1 \
  INSTALLED_LOGIN=1 INSTALLED_LOGIN_PIN=0 INSTALLED_COMMAND="$cmd" installed-root-programs
```

编译专用 PS/2 占位，`cmd=1,0,1`，未配置独立批准，不复用旧封签。两次命令档的未签封 PE、受保护终端与代理对象、6 个 ELF 摘要分别一致；命令档 6 个、非命令档 5 个 ELF 与前置独立交付相符。

| 构建 | 未签封 PE 字节 | SHA-256 |
|---|---:|---|
| command | 759,296 | `1cb77503dc59293fda83787fa8e78b936b7dd6c468606cf9a3a55b84ab70e9c3` |
| login | 741,888 | `385b12974e4f0cdefe9ee2b6c45d4fb1aabf971c368836c816d8de807a665c2c` |

## 完整日志的 SHA-256

仅保留摘要、关键计数与结论，不附全量日志或二进制。

```text
766184a3040cec6ce16ab91baa59170eb17cfd54cd453a5087299faf6dd235ab  asm-command
766184a3040cec6ce16ab91baa59170eb17cfd54cd453a5087299faf6dd235ab  asm-login
766184a3040cec6ce16ab91baa59170eb17cfd54cd453a5087299faf6dd235ab  asm-repeat
6ecb805be2c7d066b24e6ba860d1ec13f66c39b8f4a841ad2c16db3c4919ea0e  build-command
1bccb3c52f17042c4a79248e90652037097ad5f5f357d36418adc8b12680edd7  build-login
03df8c91d60b5baab67e75d3aa0590bc26395469b99cdad352da8bc951d10bea  build-repeat
aa767c392f81ddbe8b5d631f784a449e14b592aff8415cc0baf3f0b25dc8b725  client-final
aa767c392f81ddbe8b5d631f784a449e14b592aff8415cc0baf3f0b25dc8b725  client-regression
145c7974027d51758fe083cd0912ef244e8058d81947f31636ed7f7bd48c995f  console-final
25fda056fd0ab247a052456345c0a76a0b41bee2966b6a959a7a961642dabbdf  console-regression
766184a3040cec6ce16ab91baa59170eb17cfd54cd453a5087299faf6dd235ab  disassembly
e9686ca0ffaa18b2f5855e1bccb8bad260188083a25e9b0bbd054056b1ae2580  guard-diff
4fe5142260a82df33b9772fa64ad4651546672dd810b59a1abaa37b96eb7b4af  hashes-command
93b7cbf949421232037512cc3d8f096321002430a91d71b852089f2f5d5dd722  hashes-login
4fe5142260a82df33b9772fa64ad4651546672dd810b59a1abaa37b96eb7b4af  hashes-repeat
3cc64fc81412f0ee0049a6f16bd59cf74a8bc63a7f554ee8017df21ea6932b39  noauth
090fedd2f6206ca2000853d2ea73573bf11381198b44a2b84f3d2334e58fb8d9  noauth-final
a901eb673834cd6fc788efe3455c58c2c5cd97f896b3f0f6453e1ddd09725100  owner-model
2f18ebe21b9d78c2ac441438a3cb86467c597b9dbee04d362a61399d132a5e93  preflight-command
2f18ebe21b9d78c2ac441438a3cb86467c597b9dbee04d362a61399d132a5e93  preflight-login
2f18ebe21b9d78c2ac441438a3cb86467c597b9dbee04d362a61399d132a5e93  preflight-repeat
a5a3149ca60a837ad9791bc3e0d792d8f134e2fa0aa3b804678608e434ee9afb  regression
e80a9230ef9b74d8a86e470bbf2443f2b44dee7e892f92096458c18f9f881824  regression-final
b72182d8df2baf8620152c8524e9de0dd5c1df07b290ba119ab53f70980d0aaf  symbols
b72182d8df2baf8620152c8524e9de0dd5c1df07b290ba119ab53f70980d0aaf  symbols-command
b72182d8df2baf8620152c8524e9de0dd5c1df07b290ba119ab53f70980d0aaf  symbols-login
b72182d8df2baf8620152c8524e9de0dd5c1df07b290ba119ab53f70980d0aaf  symbols-repeat
```

**未验证**：真实核验工作线程调度和回收、受保护记录及熵源、密码校验成功/拒绝、真实登录、Shell/原生程序、持久卷写入及重启、Legacy/UEFI。主仓没有这个完整登录代理，不能单独套用增量；本记录不构成合入或里程碑验收结论。
