# 受控原生进程：同一子项抢占与等待的宿主复核

主仓正式提交 [`3072c0fbf5af91390b1cd162300d8d7c9f8cf9d8`](https://github.com/KSL-SERVER/MeridianOS/commit/3072c0fbf5af91390b1cd162300d8d7c9f8cf9d8)，提交树与下面实际验证的源码树一致。

2026-12-27 UTC，Linux x86-64 容器，Rust 1.85.1、GCC 14.2.0、Clang/LLD 19.1.7、NASM 2.16.03。主仓基线 `92c3b77dfdeae7ce83eab71e20d504bdaf790f09`，四文件补丁 SHA-256 `6a2edb89525690cba136862fc069b7203a9a3d8892cc15191e1eaeebacb76ef4`，独立重放源码树 `ee0f656029c3db17d14b3acf77f0b1f027005bc0`。本记录仅为宿主与构建；真实来宾另记。

## 判据与范围

原组合的时钟 PID 与消息子 PID 不同，不能用前者证明后者曾被抢占。新增只读诊断仅在显式 `NATIVE_WAIT_DIAG=1` 中编译。直接父项首次成功收取已脱栈、已释放映射、正常退出子项时保留其实际计数。父项也脱栈、正常退出且值相同后，内核监督者可在收取父项前按父 PID 查询。未增加系统调用、执行许可、调度动作或用户可见计数。父子静态 ELF 与 [2ede34e4 的组合](https://github.com/SDCOM-0415/MeridianOS-archive/blob/main/stage3/2ede34e48490aec627cd9c4817b31d5450392b3b/native-pair-ipc/REPORT.md) 两份 SHA-256 一致。

## 重建与验证

从基线独立检出、核对补丁散列与暂存树。仅预置原 Makefile 固定的工具缓存（`f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，11 个文件逐项校验后再复核），不沿用编译产物。下面 QA 表示本地临时只读夹具，输出使用全新目录。

```sh
git diff --cached --check
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_CLOCK_DIAG=1 NATIVE_WAIT_DIAG=1 NATIVE_HANDLES=1 NATIVE_WAIT_IPC=1 all check iso usb
bash "$QA/host/run.sh" "$OUTPUT"
bash "$QA/verify-config.sh"
python3 -I -B "$QA/guest/run.py" --check
```

- `make check` 的五个宿主程序、23 个 Python 单测及构建通过；Python 中的固件/加速器测试为模拟，不是启动。两次独立构建的普通 PE、Live PE、BIOS、测试盘、ISO、USB 与三个内建 ELF 均逐字节一致。Live 1,030,656 B，硬限 1,031,680 B，余 1,024 B。
- 无通道 WAIT 宿主夹具：GCC O2+UBSan、Clang O2 各跑基础与扩展配置，共四档，每档 336 对，真实调度、进程和地址空间账本，硬件返回模拟。每档 308 次首次收取及 308 次拒绝再收，28 孤儿、28 超时、56 取消、28 创建回滚、56 清理延迟；224 组正常读数，112 组不满足条件均为零。非监督者与嵌套各拒绝 196 次，336 次回收后、334 次换代无残留。每档 7,000/7,000 帧、700/700 主体回收。未执行用户指令；此夹具不验证真实消息或硬件抢占。
- 首次关闭态比较未通过：原始 C 对象有调试行号差异，剥离调试段后仍差 COFF 文件头时间戳。复查四组 `PROCESS_TASKS:NATIVE_GATE:NATIVE_HANDLES`（0:0:0、1:0:0、1:1:0、1:1:1，时钟与门同开关）：核对 x86-64 COFF 格式、无调试段，只排除头部字节 4–7 的时间戳后其余逐字节相同；Rust 对象直接逐字节相同。诊断关闭时未引入新符号或输出。五次开关轮换通过，四个无效组合如期拒绝。
- 离线串口解析器合成 1 正、25 反通过。真实双固件分别须满足双时钟、父子身份、16 B 单向收发、两次关闭、接收与等待分别唤醒、完整退出码及拒绝二次交付；同一消息子项须有 `child-timer > 0`、`child-resumed == child-timer`、`0 < child-preempted <= child-timer`。不推断抢占发生于 SEND 的哪一侧，或将受控程序视为普通账户、任意程序、Shell 或持久存储验证。
- 复核原生 ABI 文档的 38 个内部链接，README、路线图、设计、决策及启动手册未变；不更改阶段或架构结论。

## 摘录和完整输出 SHA-256

```text
PASS counter_cases=336 normal=224 hidden=112 live=812 other_thread=196 nested=196 after_reap=336 reused=334 real_scheduler_switch=168 no_switch=56 (host simulated HAL only)
PASS parents=336 children=336 ordinary_waits=308 repeated=308 zero=112 max=98 orphan=28
WAIT_TURNS_HOST_PASS
CONFIG_PASS
PARSER_SELFTEST_ONLY synthetic_positive=1 rejected=25
```

| 范围 | SHA-256 |
| --- | --- |
| 首次构建，通过 | `4b41a25de04884311aebc2a71b12a0c74c5ac6463564cf5d3b2727d1bb2a2d9d` |
| 首次宿主四档，通过 | `88c24b0902733be6a1a81f13cdd9e721bedc156d766fe0c39e17130068b0f9fc` |
| 原始 C 对象比较，失败 | `c5e2f98604fc57ec644737595cc76d3bc22b13512e177353e438277c4f5d5134` |
| 剥离调试后原文比较，失败 | `aefa52839935a37d12608d6cebd8f2bb0550a0397f7540a7e0a1c54a6cdc36e4` |
| 首次解析器自测，通过 | `93ca94c01865902fcea5e27f64cb981704a15a677a6537e139ad27f60dc754e2` |
| 独立重建，通过 | `5ccb4ec2a4d0c361d51160bd2b327ded8c1847bced63898699448e3ae2ca26ff` |
| 独立宿主四档，通过 | `b6601421a3c90ed890a1c5c9750116e75f8b16dcfc26311ca0b212c40ed05b1d` |
| 关闭态等价与配置，通过 | `dbf3052739e7cf65c24045cf9d0bdbae5b9181b19daa6a00144c97ec2a47cc6e` |
| 离线预检，通过 | `db848dea1a2caab24923d858a4aa90b196d6ef88af07804b5c001544b8fa5668` |
| 产物对照和文档，通过 | `a9d03ca79af1e898aa29dcb766fa7c9666f3b0ff06543df9f37c9536e9b42231` |
| 宿主入口 | `8b4f77391909d2d8a895207e94abeba02632537a7f0505af76f4bc404ed8bc99` |
| 宿主断言 | `51d7c75d723c35158588e1d4eda5ba69cc748e2aebb352924f5636e8158ff815` |
| 配置复核入口 | `811b49dc93e5ed21f511230321860a77d63706d39e28c61e0281af3ee5bf03c1` |
| 串口判据 | `d0b595d8d26c55df126876258dc64e204c958fe1c5338c6540f8299d90462b2c` |
| 独占运行器 | `e06b11e2cb256a3e750399ec268c0d02130f7adb84c4d7b535d0bb5cf5b9c313` |
| 普通 PE | `6680a9174ca53a0054e37f94f64216a36b8d2cf8040817a5acbf184443d93155` |
| Live PE | `348e1709d520c37660abacc1fc70c00b0933433b97e5994e148e9645d1121786` |
| ISO | `356c10b0d66bd250641a933ae003dd8efdd521a3a14b3208d05874c4e899cf63` |
| 独立 USB 映像，仅构建 | `2dfb61758456890ff7c2d164354c088b7dba28802ef438335232c39e3b18b8d0` |
