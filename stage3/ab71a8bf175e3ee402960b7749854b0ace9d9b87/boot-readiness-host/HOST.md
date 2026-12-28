# 安装态启动拒绝与首次挂载读取的诊断边界

2026-12-28，主仓 `ab71a8bf175e3ee402960b7749854b0ace9d9b87`，树 `c127ee16b10836ad8536b4f73bee7f74c77d4b93`。独立 Linux x86-64 容器，GCC 14.2.0 + UBSan、Clang 19.1.7、Rust 1.85.1、Python 3.13.5、Git 2.47.3。仅宿主；无设备、虚拟机、加速或可截图画面。主仓无改动。

## 判读顺序

- `src/boot/installed/main.c:183–210`：本轮出现 `init not published` 即未进入服务循环，不能归因于该轮挂载首读。单看私有进程状态 4 不足以认定缺少哪项授权。
- 开启签发档后，`installed_providers.rs:84–99` 先检查终端、保留和连接，再检查认证后端。`protected_console.rs:258–265` 在设备保留前要求设备与保管方俱在。故缺终端、设备或保管方都可能是 `protected console unavailable`；`credential provider unavailable` 指后一道准入未通过，含最后整体复核，并不独指未登记。授权者保留无组的拒绝类别，监督者在撤销前读出（`src/kernel/installed_authority.rs:274,291`、`installed_supervisor.rs:141–148`）。`log.c:15–24,52–61` 的引导日志仍可走串口，不能当作受保护的服务输出通道；不增加细分内部状态或转发服务错误流。
- `init task scheduled` 也不等于就绪。原生 init 退出码 9 是就绪未确认，除超时外也可来自其他接收错误；收尾不完整可由 13 覆盖（`src/user/init/init.c`）。只有显式 `INSTALLED_MOUNT_TRACE=1`、init 失败且已排空才可能打印首次挂载观测（`main.c:229–246`）。`first mount` 的前两项为 2、1 才表示首条观察 READ 的 TIMEOUT；第 3 项 4 表示首轮 pending 时已到期，5 表示已过该时钟检查，不能据此说已完成采样。BIND、首读、READY 各有边界：READY 仍复核首读截止（`installed_storage_broker.rs:276–280`），不属该跟踪器。无记录不代表成功。
- 该树实现中独立认证、保管和普通会话签发三个登记函数仅有定义；PS/2 设备接线不等于备齐这些来源。另有 `src/user/logind/native.rs:97` 传入 `None`，`lib.rs:236–241` 在发就绪前拒绝。需要同一获准构建和实际根卷、匹配的受保护终端与认证后端、正式发布 init 及受权挂载服务后，才能在来宾定位真实首读。登录链还需受信 logind 分配与会话签发。本组不复现历史故障，不证明任何实际部署、登录或持久化，不勾路线图。

## 复现与结果

在上述干净主仓检出执行，`TESTS` 为本组 `tests` 绝对路径：

```sh
git --version; rustc --version; python3 --version
gcc --version | head -1; clang --version | head -1
python3 "$TESTS/check.py"
```

- 源码核对登记引用、拒绝保存与读取、就绪失败码及排空后输出位置。每组编译器在签发/受保护终端/首读跟踪的 000、100、110、111 四种分支编译实际 `start_init` 与 `log.c`；输入仅为否决状态，比较文本及串口 CRLF，禁止进入事件循环。空终端取自真实 `Security::acquire` 的无表路径；后端不可用仅为格式化枚举输入，不模拟成功保留。合计 34/34 条拒绝输出相符。
- 各档另调宿主编译的真实 `mrd_logind_v1`，SDK 解码合成记录，调用替身仅答基本元数据、空轮询与丢弃的错误流。8/8 次均为该程序私有退出码 5，无 SEND。未构造提供方、凭据、回执或会话。
- 两编译器各 7 例向实际跟踪器单独注入标量事件：空记录、入队前绑定超时、首读两处超时、拒绝、未闭合、回复后截止。14/14 次格式及重复输出抑制相符。跟踪器中的成功标量只用于推进记录器，不发生实际绑定、排队、I/O 或成功启动。

关键日志（节选，其他档同判据）：

```text
gcc rust=2 authority=0 protected=0 trace=0
refusals=2; serial and text exact; no loop; absent logind assignment: code 5, no SEND
clang rust=z authority=1 protected=1 trace=1
refusals=5; serial and text exact; no loop; absent logind assignment: code 5, no SEND
observer case 2 exact, repeat silent
observer case 3 exact, repeat silent
```

完整执行日志 SHA-256：`956358f38c3b7ffc9023e9dc010e5e75c33d2c5222a2dccc234a8d5bc19a64c7`，通过。无主仓补丁。

集成侧在独立全新检出重复运行 GCC/Clang、四开关档、真实拒绝日志和标量跟踪。34 条拒绝输出、8 次无分配退出与 14 条跟踪记录全通过，重复记录静默。合并日志 SHA-256 `edceadac520cacacafe51daebdf58231477f686fb1ee6f47f31ad45d8f1da356`。无接线变化或实际启动。
