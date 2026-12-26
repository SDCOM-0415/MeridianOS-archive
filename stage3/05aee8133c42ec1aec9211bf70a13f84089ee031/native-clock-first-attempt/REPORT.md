# 原生用户态双时钟：首次 SeaBIOS 验证未通过

2026-12-26 UTC。已发表基线 05aee8133c42ec1aec9211bf70a13f84089ee031；测试为未合入的精确暂存树 8d54db55c6bc8ca61f286e922a4bb0c498ee2ef3，保持与默认模式独立。诊断 ISO cd4633de7ba9c154edaeddd859b6c6fc755e61b35c44848c7f732b48ec5a38e8。构建用固定工具集 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da。普通容器中独占 QEMU q35 单核 TCG、无联网、无硬盘、只读 ISO。

命令：以 PROCESS_TASKS=1、NATIVE_CONTEXT=1、NATIVE_GATE=1、NATIVE_CLOCK_DIAG=1 和 EARLY_RUN=0 构建 iso，实际启动 SeaBIOS。只运行内建正常时钟业务，不提供外部程序。预期两个不同 PID 各至少四次相关正常调用后继续计时，timer>0、resumed=timer、preempted>0、正常退出原因 257，实际未满足。

两进程发生受控异常，均在首次计时抢占前退出；回到维护 TTY。首例不通过即停，未运行 OVMF，未保存截图。编排结束 QEMU 进程，不是来宾关机。不勾任何验收项。不属于普通用户态自定义程序、IPC 或根卷测试。

预检初次将暂存树误按 HEAD 核对而中断，未启动虚拟机。复核 Git 的完整已暂存树等于预期，且无未暂存源码或额外文件后通过；镜像和来宾配置未改。

关键串口输出：

```text
NATIVE: clock pid=2 timer=0 resumed=0 preempted=0 calls=3 reason=259 elapsed=0
NATIVE: clock pid=1 timer=0 resumed=0 preempted=0 calls=4 reason=259 elapsed=0
TTY1 OS:/> 
```

## 原始记录摘要

```text
6f93be3f95ea3da335904d9d1bc49ecbd11471fa7016d2d0b501e4e172edb7dd  diag-05.log
628d284c2f69248208de97f58e447523d5e5ac64f8d970b18925e00a906dbedf  native-clock-guest.log
f8badf9065dd06886be7595a69272219dff93734665498a6de1bebdca6e695f3  serial.log
67a70adfb786cfbf359307eb26a21f277d146a4dacb403fd0507eb1bfd3555b9  kernel.log
7f1112ab05da88d0c5d50fd37cd1a0f645348fd1f5b77f27a480d35ecaa826bb  qmp.log
f9a0bd6d5e1d808b008398c3908f7520738cd303199c37449c2a026b41129015  stderr.log
```
