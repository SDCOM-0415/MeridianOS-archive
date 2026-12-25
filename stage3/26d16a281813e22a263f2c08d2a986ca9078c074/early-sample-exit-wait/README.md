# S3-PROC 子项：内核启动者非阻塞收取指定样本的退出结果

集成前独立验证。主仓基线 `578ea4973f620b15060897bf89793b70e5d8d4c7` 加上一批容量补丁（父树 `97b68c2016b061a9f1fe15e6a504282256041813`）。本地候选 `0ebc6dbe2246ac16e20450c1d71818011d68218f`，树 `e9e51ac2272485089920dea8fcbed3581157d795`，补丁 SHA-256 `c7bb8e83a0ec734e56d8aede963ffcee7fe43fbd7cddbf2cc5853153df495bb8`。最终主仓提交需按集成记录另核。

2026-12-25 UTC；x86-64 Linux 云容器，UID/GID 1000:1000，umask 0077，LC_ALL=C，TZ=UTC。Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2.0、GNU Make 4.4.1、NASM 2.16.03、xorriso 1.5.6、mtools 4.0.48、mkfs.fat 4.2、Python 3.13.5。每个配置使用干净检出，预置固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，由 Makefile 逐文件校验 SHA-256。未运行客机、真机或使用物理磁盘；无运行截图。`$archive` 指与下列摘要对应的本地夹具目录（不随本记录保存）。

命令：`nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [开关] all check iso usb`。默认不加开关；紧凑对照为 `RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1`；观察开/关为 `EARLY_RUN=1 IPC_ENDPOINTS=1` / `EARLY_RUN=1 IPC_ENDPOINTS=0`，开也是 `EARLY_RUN=1` 的默认 IPC 选择。各次 check 均执行 surface、boot-map、TTY、console、Shell 五个宿主程序及 23 项 Python 测试。日志中的固件/加速选项是脚本单测，不能作为实际启动记录。

## 范围与构建

开发配置下，C 的 `os_early_proc_boot_v1` 在核对退出摘要并关闭观察端后查询状态，再实际调用 Rust `os_early_proc_try_wait_v1`，比较收取结果与之前的只读查询。仅创建记录的 BSP 控制台线程可操作，身份由内核调度器提供。未退出不阻塞；销毁失败保留整个结果与所有权，成功仅消费一次。旧 reap 共用消费路径。两组观察配置的普通/Live 链接映射均包含新符号；默认和紧凑不含它，四种工件的 SHA-256 分别与仅有容量补丁时一致。

|配置|结果|普通 PE (B)|Live PE (B)|余量 (B)|原始日志 SHA-256|
|:--|:--|--:|--:|--:|:--|
|监督者观察开|通过|481,280|1,028,096|3,584|`975b3169ce85bcea68a8090541b2b2dd847617cc24fbf86638fae0c6556a3007`|
|监督者观察关|通过|475,136|1,015,296|16,384|`afae0c27ae8971b51d81e20f0aa52f00bf445aecf4113ee6498d321454dcf58b`|
|监督者默认|通过|477,184|1,019,904|11,776|`c0a6a227f095ad5446ca04c1d67e9021202c83d1aa446b023caa0f4e02868384`|
|监督者紧凑|通过|483,328|1,031,680|0|`2fe998a1078c7ea0dfd475bf226780fc1a37ae12e1f6a968e09f0a552ea4e407`|

## 状态与错误路径

主仓根目录运行 `nice -n19 bash "$archive/tests/early-exit-wait/check-compact.sh" "$(mktemp -d)" "$archive/tests/early-ipc-size"`。实际 Rust 账本、C 观察流程及 IPC 开启时的紧凑 Rust IPC 实现参与链接。启动镜像、用户空间、映射释放、调度身份和硬件返回是宿主台架注入的受控结果，无用户代码执行；不触发事件订阅。C 端 ASan/UBSan，关闭泄漏检测，Rust 未插桩。

- IPC 开/关，20 次独立直接状态测试及 16 次启动者路径，共 36 个独立宿主进程、211,245 项断言。62 次模拟映射收回、62 次退出回调、8 份实际 IPC 摘要通过核对。日志结束 `HOST_LIFECYCLE_COMPACT_PASS`，完整日志 SHA-256 `43c3ecd616e06186e7ffe433d0119fe9b4ecef6911d1e3c73ba9a5340c0736db`。
- 测试涵盖 ID 0、无效与已消费 ID、错误上下文、高 32 位不同的模拟创建者、准备失败不占号、两实例独立、运行中查询与收取、七类终态、退出码 0/255、退出摘要前后仍保持 RUNNING、反复销毁失败后重试、旧 reap 与新接口互斥、资源耗尽降级。TIMEOUT 是注入的进程终态，不代表实现了等待超时或取消。
- 早期草案 `6697a868dd5e95b8e49924f677ad0dba4e5d69cf` 在 `91d2d0aa48b425426f7a978119df0b9b92e01ce2` 基线上运行同目录 `check.sh`（第二参数不需要），IPC 核心按 opt-level=2 编译、无事件与发现扩展，36 组结果一致，日志 SHA-256 `916de7fcbd3d7176644ec24f026979d312713315de8cc79aa6465fcd95f3ea48`。早期宿主 Rust 独立编译及未解析符号核对 `e3e16daaa70c1e784e94ae46deadc66684d2d47a3ca0c082f3ef416849f22fad`；文档标题、围栏、勾选项、相对链接核对 `5ad27038a6e4654daf3843d574d6ef0dfa8d35e668e7e79904bfd4a235dfd2fb`。初版构建与对应失败记录如下；超限在父树即存在，容量批已保留原树失败和解决记录。

|配置|结果|普通 PE (B)|Live PE (B)|余量 (B)|原始日志 SHA-256|
|:--|:--|--:|--:|--:|:--|
|草案默认|通过|477,184|1,019,904|11,776|`b39b291b299bd8aab0aeb1b99f0360a551e5f74a987a1b9f874d1b31b6755e82`|
|草案紧凑|通过|483,328|1,031,680|0|`bfd97f2873398f45fb467b375bd19c7aedd0535f5af5fbcb6d19541809c38fb8`|
|草案观察开|失败：Live PE 超限|484,352|1,034,240|-2,560|`8a36bd476c8b7492b39ffbfcd89ab249b214b4c7e61590b0c4eb4b4a2ac52233`|

未验证真实用户切换、硬件退出、实际私有物理帧销毁、双固件启动或运行截图。不是普通用户父子进程、阻塞等待、孤儿接管、用户进程 IPC、抢占调度或新 syscall ABI；未勾选路线图条目。

- `check-compact.sh`：`ab770e245334965d7503d09dadf9cbbfbe1d4cdd140db32755ae0572af9a2d1f`
- `check.sh`：`2068e10c631e1f93b77f7ecaead6fbc448cfa2f4ca24352f64a977c4d20ed4d9`
- `early-wait.c`：`18abb48d60358357111d2ef9dd052db9798b7a2fa605f2f5600fdaeb795f2d69`

## 已推主仓整合树复验

主仓 `26d16a281813e22a263f2c08d2a986ca9078c074`，树 `bb46005e4113073a6fddc000362a73099b0ada5e`，父提交 `090e724706772075230f4f5bca457b3b142ba4a2`。沿用上述命令和固定工具，四组 clean 构建均通过；观察开/关、默认、紧凑的 Live PE 分别为 1,028,096 / 1,015,296 / 1,019,904 / 1,031,680 B。真实 C/Rust 源的宿主分离夹具在最终源码树复跑 36 组，末行 `HOST_LIFECYCLE_COMPACT_PASS`；未启动实际样本、未运行客机、无截图。两次测试结果不累计。仍未提供普通用户进程、父子等待、抢占或原生 IPC。

```text
0fb08e7ebe9c1bcf6470e021b5ba011fae158686e3e011581049d3d5ce0fc607  wait-on.log
1171df1fd9aaddd6d7902a24bc1e10c4462639d64aef00f5f8e24c6c80077753  wait-off.log
196661018ce069123a0e4d9e2edbfb709da966869d868a78ff4377875585fa9d  wait-stock.log
4673ae675d2a2303ab377142c1caa0592b66bd06975d486cb34f2de149cbcd83  wait-tight.log
4a3f4be36d7ddef5444794103063680573b7a560caf3e5ea40cb8cf7347bf600  host-wait.log
```
