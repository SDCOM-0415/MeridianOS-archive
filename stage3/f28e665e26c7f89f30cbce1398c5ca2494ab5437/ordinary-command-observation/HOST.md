# 前台命令抢占、等待和 IPC 的一次性观测：宿主记录

主仓正式提交：`f28e665e26c7f89f30cbce1398c5ca2494ab5437`，与下述宿主复核的源码树一致。

2026-12-27 UTC，Linux x86-64 隔离容器。基线 `75f88c4f535b4a01ac917ffd83f2a38b77166f0c`，复核树 `10c16068a22bd5528895d66d59799dff0db2b706`，补丁 SHA-256 `5a0c94e29ab3efe0bcd3faa5aa285c19b9e9d4fb3e78f18ec35b4b20e9acdc29`。无来宾执行、无真实登录或磁盘写入，故无来宾截图。

本批只核对观测判据：使用真实进程、调度、IPC、PTY 与地址空间代码，复用既有宿主合成会话及模拟 CPU 返回，用户程序在宿主编译运行。6 个部署 ELF 只核对摘要、映射及关闭态等价；没有执行其机器码。没有添加签发方、测试授权、用户查询、延时或软件计数替代真实抢占。

## 构建

Rust 1.85.1，GCC 14.2.0（O2 + UBSan）、Clang/LLD 19.1.7（O2）、NASM 2.16.03。部署目标只取离线构建用的合成标识，不对应任何已批准的来宾目标。下列 QA 为仓外宿主夹具，非主仓命令。

```sh
git diff --cached --check
make -s -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check
# 基线及候选以开关关闭/开启、另配 INSTALLED_OUTPUT=0/1 构建对应档
make -s -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 SERVICE_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_SESSIONS=1 \
  NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 EXT4_PROBE=1 INSTALLED_AUTHORITY=1 \
  PROTECTED_CONSOLE=1 INSTALLED_PS2=1 INSTALLED_COMMAND=1 INSTALLED_COMMAND_IPC=1 \
  INSTALLED_COMMAND_TRACE=1 INSTALLED_OUTPUT=1 installed-root-programs
bash "$QA/config"; bash "$QA/usage"; bash "$QA/compile2"
python3 "$QA/matrix.py" final
```

- 11 个固定工具文件通过 SHA-256 校验；普通构建、5 个宿主测试程序、23 个 Python 测试通过，固件与加速器检查为模拟。配置 4 正、8 拒绝，普通、Live 和 USB 目标未带观测开关；8 个文档链接及补丁重放通过。
- 关闭态与基线的安装 PE、process/space 对象和 6 个用户 ELF 均逐字节相同，PE SHA-256 `d1e08d392d88d2061a4259b47566c165abb201a780b4d12c0bc72406146ff190`。启用态两种部署中 6 个 ELF 未变，含输出档的 53 个已有内核 C 导出名称不变。两条固定文本仅在试验内核进程对象和对应 PE 中出现。
- 开启观测且带输出：697856 B，SHA-256 `4beb29a64d05f0a5a7b018e73e2b27cd7bac2262ddd238dec457a5e7bdfa3b1e`；不带输出：689152 B，SHA-256 `c08891da5664daa7f4723c34659083432812c2f422a3ee2c08ca2fc1034c2d84`。
- 单独抽取原计数判据以 Rust O0、Os 各验 6561 组：6453 组计数不一致、饱和或缺少必要调用而拒绝，24 组有效但无切出，84 组有效且有切出。该判据只是总条件之一。

## 宿主矩阵

两种只读布局 A/B × 两种 C 编译器 × 60 场景，**240/240 符合预期**，逐案检查资源清理和零写入。下面是诊断分支验证次数，不是登录或来宾抢占次数。

- 20 次满足同一授权子项、实际调度切换与恢复、正常零值退出、阻塞 WAIT 唤醒、回执收取、CLOSED 和下一次提示长度；每次启动仅一条肯定标记。
- 20 次正常交互但未证实抢占或阻塞 WAIT：没有时钟、仅时钟未切出、切出发生在其他或后续子项、领袖开始等待时子项已退。仅输出明确的 `unverified`，不能判为通过。
- 200 次两种标记均不发，包含关闭观测、无授权、WAIT 取消重等或超时、重复 WAIT、额外 CLOSE、错误回执、异常退出、收发撤销、已关闭方向、重新登录等。单独在提示写出后、永久监督者复核前使 11 类绑定失效，覆盖来源丢失、PTY、UID、视图、账户与凭据代次、会话、空间、任务、进程及截止变化，四档全部静默。

```text
OBS case=OK simulated=0 switched=0 emitted=0 unverified=1 parent_irqs=0
OBS case=OK simulated=1 switched=0 emitted=0 unverified=1 parent_irqs=0
OBS case=OK simulated=6 switched=3 emitted=1 unverified=0 parent_irqs=0
OBS case=OK simulated=6 switched=3 emitted=0 unverified=1 parent_irqs=20
OBS case=WAIT_CANCEL simulated=6 switched=3 emitted=0 unverified=0 parent_irqs=0
MAIL case=WAIT_CANCEL starts=4 waits=4 sends=3 recvs=3 closed=3 expired=0 cancel=4 wake=0
```

初轮未通过：两目录普通 PE 有 8 字节 CodeView PDB 标识差异，用同一可复现配置重建后字节一致。旧宿主夹具在程序返回后另行关闭输出、在 WAIT 后追加重复等待，不能等同于已封签程序，首轮因此没有肯定标记。按程序实际调用顺序重跑，并保留额外操作作独立反例。迟等初轮在子项先运行时触发宿主审核断言 `firm && child_pid`；改为从已经返回的 SPAWN 结果先取实际编号，领袖续跑后再次核对。没有改动内核条件或用户程序。

## 来宾验收前提（尚未执行）

须先由真实部署登记登录来源、独立的命令收件箱策略，根视图与服务正常、受保护终端完成普通账户认证并获前台命令与收件箱双授权。缺少任一项即不得用夹具或内建时钟样本代替。两固件均须用同次构建和封签的完整系统，首个收件箱命令可用 `mrdargs-ipc one 'two words'`；分别验证屏幕独立两行输出、交互提示返回、无协议错误及内核日志。自然未发生切换或阻塞只记录未验证；静默必须另查前提和失败原因。标记自身不能证明登录、通用抢占或文件持久化。

## 完整日志 SHA-256

合并项按文件名排序，依次散列文件名、LF 和原始字节；不归档原始输出、构建件或夹具。

| 项目 | SHA-256 |
| --- | --- |
| 早期普通路径首轮，多余关闭导致无标记 | `67b7fb01605b4ee5c033b66bf8e501d3013c96b31a9085a543389a4aaba1c62b` |
| 早期调用顺序追踪，确认额外关闭来自夹具 | `e7aadcfb0a1428fd62709d31a402895754443ad3e8256b2796b0ae3a3f97e0c2` |
| 早期两目录非复现 PE 比较失败，后以可复现模式重建通过 | `e462430b816f36ab2b8455faca3fb2063bdf1479709a9f0e3e01880045fe74fd` |
| 配置及负向配置检查 | `3f9514a0927bc7a0f1ed92b552149f8ddae76cd4363b12d28d5720637477677c` |
| 可复现部署构建和关闭态比较 | `86bd0b2fb7a240c410f7f89c41b954950a0ee67ba4fc2e4f5e62838637234377` |
| 原始工具校验及普通 all check | `c789f9dc8fac9f9732ad061b328c31617f418c2dc92f71c96c54643e457a9e33` |
| 补丁重放、链接与符号检查 | `e8c2fbf78c307a897dcbba61850e4e905bb3d277b6fdae44c295936bfae07e12` |
| 计数边界 | `cb2003bdc19ab868f6755d2e57ea18209363e69056261b85a2a3c052580c2caa` |
| 宿主编译及两种 C 编译器链接 | `19736b3cb6d9121efdd0cc66ac9ae18835532e912e390f5e880482dad958c303` |
| 迟等首轮夹具断言失败 | `a607fb5de588b759e40ab410ac2088ec7f395a12d5dd08691bfa9b68d0bfedc3` |
| 迟等单项复测通过 | `fe99587979e1099c45438c0a471a4809d7dfea221285c07d77012bc43093b0a9` |
| 完整矩阵汇总 | `3561b35ca29cebc5f7d67e6049ad655f73dce08a2cbcf591ca4503832226e35f` |
| 240 个宿主个案原始输出合并 | `fc5e8c54513429abb8f4914eace9f07096ae9da5f1b75fa453e6a7aabbb8f9ef` |
