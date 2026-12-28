# S3-IPC / S3-RUNTIME：D-028 按值消息与前台回执（仅宿主）

- 2026-12-28（UTC+8），主仓 `8385e7d2da8eed52f6be468851ff21b31b0d2b6d`。实测基线 `f53b46e3a85604e1f8202cef5cfa6f43b01f2720`，候选树 `125302d428925cfb7d477c110afe1ec3fac8dd9d`。补丁在该基线独立应用、树比对、`git diff --cached --check` 通过。若合入基线后有其他变更，树号只指本次实测候选。
- x86-64 Linux 本地容器，GCC/G++ 14.2.0、Clang/Clang++ 与 LLD 19.1.7、Rust 1.85.1。未运行目标 ELF、QEMU 或真机；无加速、无来宾画面，不附截图。无镜像制备、凭据、审批、登录、真实内核端点、调度、映射或持久读写。**不替代普通进程通信、FIFO 背压、真实超时/取消或双固件验收。**
- SDK 只处理数值，原调用方仍检查 INFO 和角色；不验证可访问性、不授予方向。仅显式 IPC 档的 mrdargs 与 mrdsh 收发回执采用新接口，仍为 8 B MRA1 和 64 B 接收区。应用没有改为发送多种尺寸，1–64 B 覆盖的是 SDK 和编解码器。

## 复验

令 `H` 为本目录绝对路径，基线、候选分别为相邻的干净源码目录 `baseline`、`final`。PATH 的 rustc 需有 Linux、UEFI 目标；`RUSTC` 指向具备 x86_64-unknown-none core 的同版编译器。下列脚本只生成本地构建及临时对照，不下载工具。

```sh
(cd baseline && bash "$H/build.sh")
cd final
bash "$H/build.sh"
python3 "$H/verify.py" ../baseline
ASAN_OPTIONS=detect_leaks=0 bash "$H/wire.sh"
ASAN_OPTIONS=detect_leaks=0 bash "$H/app.sh" ../baseline
```

## 结果与边界

- 两种分发各以 C17/C++17/Rust 构建独立裸机调用者，无未定义符号。GCC/G++（ASan+UBSan）、Clang/Clang++ 各与 Rust 实现、实际 `os_native_decode_v1` 和 `os_native_reply_valid_v1` 比较，8 档每档相同：`requests=13178 accepted=2927 rejected=10251 replies=319056 counts=5825 not_counts=313231`。覆盖 0–65 B、超宽数值、非消息操作、空号/地址、末端与回绕、轮询/有限/无期限、错误状态与成功短传。失败时 C/C++ 目标不变，Rust 返回 None。
- 真实 Shell 循环、Rust 解析器、mrdargs C 函数和启动块编解码，**合成传输**。GCC（ASan+UBSan）/Clang 各跑 IPC 与 IPC 加 HOSTNAME、MONOTONIC 两档，每档 96 对，比对每档去地址的调用记录、诊断、输出和结束值：`requests=24826 spawns=88 sends=68 closed=64 closes=312`（计尝试，含拒绝）。四档前后记录 SHA-256 均为 `ff82c2e740a5f866ee5f5dd753eff736d2593330e6b61a0f97b2b323ad8b9dc8`。含标准输出短写、连续两个独立委派中穿插普通命令、取消与 RETRY 后只重等、无授权、重定向拒绝、错误回执和排空 CLOSED。SEND 短回包不重发。
- 首次 wire 在 GCC 程序退出时报 `LeakSanitizer has encountered a fatal error`、`LeakSanitizer does not work under ptrace`；按失败记录。仅关闭 LSan 后重跑，未作泄漏检测结论。首轮构建与文档编辑交叠，SDK 说明副本为基线旧版，`cmp` 报 `differ: byte 763, line 9`；该轮不作为最终分发证据。分发副本生成于 10:19:44 UTC，说明于 10:19:47 UTC 才写入。再次运行原有 `make -j2 sdk-dist sdk-sysroot` 后两份均一致，另按最终树干净重建复核；没有修改 Makefile。

- 宿主接口和应用对照在变更说明后运行。使用的源码、SDK 接口、解析器和编解码器对象与最终净构建逐字节一致。
- 22 个独立用户 ELF 中，非 IPC 档 17 个逐字节不变；仅 5 个显式 IPC 文件摘要变化。四个 IPC Shell 均为 20,480 B，双查询组合 R=3,992、RX=16,116 B，四页 RX 尚余 268 B。独立 mrdargs IPC 为 6,279 B。**新 ELF 须重新核准，未生成或复用批准**。内核纯编解码器对象 Linux/UEFI/none × O2/Oz 共 6 对逐字节相同，两种 SDK 说明、接口与归档核对通过。不代表构建或启动了默认介质。
- 独立复核：按同一候选树再次核对 8 档及裸机对象，wire 日志摘要与下表一致。

### 显式 IPC ELF（仅摘要和字节数）

```text
build/native-mrdargs-ipc/mrdargs bytes=6279 R=176 RX=2183 SHA256=4f7cf34c52766effef3546d2886adb4fdac8988ef0f7cbdc67a6f64cf6834d05
build/native-mrdsh-ipc/mrdsh bytes=20480 R=3592 RX=15188 SHA256=f28449240efca20a5674a80af2ab8d078b00b804576d5eb5be296e428873b515
build/native-mrdsh-ipc-hostname/mrdsh bytes=20480 R=3784 RX=15572 SHA256=ffaefa7a9e1f56eddd8b8cb9b120de065f180aeb88390de64cd5a1e81baaa99f
build/native-mrdsh-ipc-hostname-uptime/mrdsh bytes=20480 R=3992 RX=16116 SHA256=65e30101cc8496285fc898c25ff2304a6b8827012a4bbece99f7606f4a402dcb
build/native-mrdsh-ipc-uptime/mrdsh bytes=20480 R=3784 RX=15796 SHA256=65909d78c2dfaa5fa1bb879b24cad3bdc7316c6ff71f825972163de7c08f346b
PASS clean: 17 unchanged ELF, 5 explicit IPC ELF, 6 identical ABI objects; SDK sources/docs, archives and doc anchor
```

### 原始日志 SHA-256（不入仓）

| 日志 | 结论 | SHA-256 |
| --- | --- | --- |
| baseline | 基线构建通过 | `816a9a758fe0306d650b01e7982027cb97f555fbd7edb1eee03f051f06be1ffa` |
| candidate | 首轮编译通过，说明副本另见失败记录 | `ef9c26f7dc69d652fdd7f8b384319056d7cea6774054c1511cf56534593679e8` |
| copy-first | 说明旧副本，不作交付依据 | `a6586414aae5f48db8d5439db1ef8c446d7c443efd3d0b21409a617e4aa042c6` |
| wire-lsan | 失败，容器不支持 LSan | `0afa597d7525831307062db7b37e50e91437a37ab702ce50fe72f114ce0431a9` |
| wire | 接口矩阵通过 | `998804ffe839267e6ac4bde750665ffc8191cfe799f9c6973b5aa188d1b26595` |
| app | 应用对照通过 | `389951a611406d69fb66fafbea80e0d3532a7a1be9aa19f7daef01b17788cd32` |
| replay | 按基线重放相同树，六项源码与净树相同 | `f81d1ea1aa349400f050eff2c16980c3207e6a4b427838be73ac35a58caf2e36` |
| incremental | 增量说明、接口和产物复核通过 | `13329cab0e9df2a22ca7e2dc680ca89fa35091a9fb86a848aa363366dc552003` |
| final | 最终树净构建通过 | `144edef57fb8354ff6565a2787c7744752e63ff7217a2d4a6263465482b1f2e9` |
| verify | 最终树比对通过 | `be0f16b0840070642075309c0cd077dd5cbeb68f3d34c1527eda674c655115aa` |
| handoff | 宿主测试用源码、两套接口和编译输入与净构建一致 | `afd365071a4809f2efad97f93d9202df8611e06b47370f6de2bf63a313869c22` |
