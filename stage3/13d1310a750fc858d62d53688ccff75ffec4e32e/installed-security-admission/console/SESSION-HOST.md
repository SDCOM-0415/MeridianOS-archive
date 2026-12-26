### 受保护终端、启动授权、普通会话：同进程宿主交叉

2026-12-26 UTC，Linux x86-64 容器，rustc 1.85.1、GCC 14 + UBSan、Clang 19.1.7。下列两组仅作交叉复核，不与此前授权组件的 144 例合计。操作在主仓源码外，未运行来宾，无画面。没有读取宿主账户、键盘或凭据。

- **正式树** `d925ee7eb913ac0373e495cef178f3a83c3cf0bf`：独立检出后核对无源码差异，并对 ROOT 内 HOME、独立 HOME 两个只读样本的五个 ELF 逐文件 `cmp`。宿主编译加载该树的授权签发、调度、部署映射、IPC、受保护终端、普通会话、TTY、PTY、登录与密码核验库以及 init、mountd、deviced、mrdsh 入口源码。
- **仍由宿主模拟**：CPU 回合、硬件和专用输入设备、凭据与账户的临时内存后端、登录库和内核间的受信分派。进入登录阶段才临时生成合成输入，至多交付一次，核验或否决后清除。登录库用 `Service::open` 接受模型，另验 `Service::open_installed(None, ...)` 仍拒绝。没有执行部署 ELF 机器码，不能证明已安装系统可登录、真机口令输入、持久账户或文件跨重启。
- 命令摘要：`bash host/objects.sh OUT BUILD`，`COMPILERS=clang bash host/link.sh OUT`，`COMPILERS=gcc bash host/link.sh OUT`，`CASES="OK NONE NO_TTY NO_VAULT NO_CRED CRED_REFUSE CRED_CURRENT LOCKED NO_RANDOM NO_INPUT CHANGED STACK NO_PTY REJECT PARTIAL PRE_TURN REVOKE_LIVE REVOKE_USER REVISION EARLY_STOP AFTER_CRED AFTER_ROOT AFTER_UID PTY_ALIAS" bash host/check.sh OUT FIXTURES`。
- 24 例 × 2 编译器 × 2 布局，**96/96**。正例 `launch=3 ready=1/1/1 init_up=1 stop=1/1/1 waits=3 parent=257/0 tty=1/1 backend=1/1 offers=1 commits=1 releases=1 turns=33 output=49 exit=37 reaped=5 resources=clean`。设备只收到严格匹配的 49 字节普通输出：两次提示、`echo session-ok`、结果及 `exit 37` 的回显；名称和秘密阶段零输出。`deposit=1 consume=1 discard=1`。
- 无授权、无专用设备或无核验方、无凭据源或其拒绝/失效，均 `status=4 turns=0`。锁定、缺随机源、缺一次性输入、凭据更代，以及无 PTY、回滚与未完整交接等未运行 Shell。首次调度前失权不交付字节；运行中撤销、修订号变化或提前停止，最多只交付已有提示符，未送入普通命令。全部案例 `reviewed=61/61/61`、`resources=clean`、`writes=0`。只读样本 A/B 前后 SHA256 分别为 `f6e1684d868786b8ced066ebe01dbf3019946576747440585470f5411e038ee5`、`8dee72cc6fa4e059bfe72a74eb3e0eb6f7399b85bfa355a5363e3d7fb59b4aae`。
- **前置交叉**：4f962fad0e1fb45389f66591985109b15aaf685e 上先叠加同批普通会话和终端，签发方仍为宿主模型。以相同命令去掉六种缺授权配置，其余 18 例 × 2 × 2，**72/72**。只读样本 A/B 前后 SHA256 为 `e49b11f5b4027b8f496fc93bc5b023840d40e04acd44da533746a2a4c318c7a1`、`2c88fd6660aaf549c329e639eb5c41e281788cea8cc12483b9d9d6f465acceec`。曾将旧基线叠加的三组件与正式树比较，因缺后续离线 ext4 变更不一致，在运行前丢弃该组合，正式组只用上述精确树。

全量运行日志仅留 SHA256：

```text
5989e4f5e5c3b09e328c2813f70f9c6f5116a13339a8f9b4456cc1c414920aa7  前置交叉单例通过（不另计）
7da3404e0319375f6defa3f5d72d2204be6c021803476ad71ecac9c214165c0b  前置交叉 72 例通过
258923ef3edd43cfcccc693769b6aeb888438b5a2919bb685894ad7d3b5e56b7  正式交叉单例通过（不另计）
1cf55a425c0fd9b35c3c9d04bd4e9bfefe87b3a1cdfcefc3677708c8c37e3861  正式交叉 96 例通过
71bbeb3b7f7ed2eaee0f4014dc4b146081ab91da3842d4511b1b4cbde32e64e1  两轮 GCC 链接通过
```
