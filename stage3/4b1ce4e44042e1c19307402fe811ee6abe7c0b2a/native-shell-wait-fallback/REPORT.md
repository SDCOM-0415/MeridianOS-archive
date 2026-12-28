# D-028：固定前台 Shell 限制退出清理重试（仅宿主）

- 2026-12-28（UTC+8），主仓 `4b1ce4e44042e1c19307402fe811ee6abe7c0b2a`。基线 `4777de548c7ccb9ffb49bb93684a1f0ff1a4e052`，基线树 `c380d70885e211d6a23e90d6addf1ddbdcf233c7`，候选树 `16f5a537b8d049019789f12b32c7203298860de3`。Linux x86-64 本地容器，GCC 14.2.0（UBSan）、Clang/LLD 19.1.7、Rust 1.85.1，Shell 真实生产 C 和 Rust 解析器，调用回包为宿主合成；不运行目标 ELF、QEMU、实际登录/授权、内核调度或实盘。无加速参数、无截图。
- `installed_command.rs` 对活子项已按绝对截止挂起。只有 scheduler 确认原栈脱离，主任务从账本消失、IPC 主体退役后，才尝试释放残留映射；`RETRY` 仅为该释放尚不能确认。没有另一个可等的调度队列、在途 I/O、或现有 D-028 用户态睡眠操作。该状态不等同正常活进程需继续等多个调度轮次。
- 固定 Shell 沿用 init 的一次 RETRY 预算：同一子 PID、同一期限，多做一次 WAIT。PID 单调且不复用，下一子项预算独立；中间收到 `CANCELLED` 仍重等但不再次获得 RETRY 预算。持续失败报原 `mrdsh: child unavailable`、状态 125，不用调用错误伪造子进程退出，不清空 WAIT 事务或提前读取下条命令。未改内核、ABI、普通取消策略、权限、领取权、回收触发或既有完整适配器的策略。
- 源码回收链：未经过成功 WAIT 的 HOME 事务没有 `output::collected`，既有内核提交路径不接受。Shell 返回后原汇编发送 EXIT；领袖脱栈后 `native_sessions::detach` 按会话撤销，走 `installed_session::State::revoke` 到 `installed_output::State::revoke` 的既有 discard / abort。未领取直接子项仍按 `process.rs` 转给监督者，收尾不确认时继续保留冻结映射和原结果。不把用户程序已退出等同清理完成。
- GCC / Clang 各覆盖前台档 8 个、HOME 和 IPC + 两个查询组合各 16 个样例：正常一次 RETRY 后成功收取、两个不同 PID 各自额外等待一次、连续两次 RETRY、RETRY 中插 CANCELLED、连续 CANCELLED 后成功、TIMEOUT 原行为和坏回包原行为。HOME 组合使用**真实用户 C 端**的 MHO1 请求构造，合成的宿主服务只用于核对交互：成功领取后才出现 COMMIT，失败不发 COMMIT/ABANDON、无重放、无下条输入、不关闭或换掉任一待收尾资源。实际宿主运行中未产生 HOME 文件。基线对照同样只发有限的合成状态，旧程序会再等到第三或第四次模拟 WAIT 后完成，不让测试自旋。

## 复验

令 `H` 为本目录绝对路径，`before` 与 `after` 为基线与候选的干净源码目录。PATH 的 rustc 支持宿主目标，`RUSTC` 支持 x86_64-unknown-none core。

```sh
(cd before && bash "$H/build.sh" && bash "$H/host.sh" legacy)
cd after
bash "$H/build.sh"
bash "$H/host.sh"
python3 "$H/compare.py" ../before
git diff --check
```

## 构建核对与日志

- 18 个 ELF 对照通过：6 个流式或独立 ELF 逐字节一致，12 个显式前台 Shell 变化并保持 20,480 B。最紧 IPC + HOSTNAME + MONOTONIC RX 用量从 16276 到 16276 B，余 108 B 是四个 RX 页内余量。没有扩布局、删除功能或改变核权；新 ELF 须重新核准精确摘要。

原始日志仅记 SHA-256（四次运行及对照和重放均退出 0；宿主日志只输出每档通过总数，基线和候选预期分支在夹具中分别断言，因此这两份摘要相同）：

```text
598ea43684eb5e727138e1ac08a21de9ca97f864390239516ab19b74b3c789e3  host.log
598ea43684eb5e727138e1ac08a21de9ca97f864390239516ab19b74b3c789e3  host-before.log
807156546118f48f825ee3943489f42c05bef3cd64fb1815b54284ce011eed38  build-before.log
f4990ea3a06e81a9e247e45a7e354da759110e3b7e88660da51c33a989e15c88  build-after.log
90a42be877e12037de543adabe783afc2115ccda8f4153866bf646e46406e8fc  compare.log
3e624993af267137b2e3298202202cc29a4183c073e1d36567ae34d2c7f26c87  replay.log
```

根代理在精确发布树重跑宿主测试，输出哈希与上述 host.log 一致。关键结果：

```text
gcc command PASS pending/wait ordinary front end cases=8
gcc output PASS pending/wait ordinary front end cases=16
gcc ipc PASS pending/wait ordinary front end cases=16
clang command PASS pending/wait ordinary front end cases=8
clang output PASS pending/wait ordinary front end cases=16
clang ipc PASS pending/wait ordinary front end cases=16
```
