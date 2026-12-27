# 双固件：在消息与等待链上确认同一受控子进程的抢占

主仓正式提交 [`3072c0fbf5af91390b1cd162300d8d7c9f8cf9d8`](https://github.com/KSL-SERVER/MeridianOS/commit/3072c0fbf5af91390b1cd162300d8d7c9f8cf9d8)，提交树与下面实际验证的源码树一致。

2026-12-27 04:13:54–04:14:09 UTC，基线 `92c3b77dfdeae7ce83eab71e20d504bdaf790f09`，实际验证源码树 `ee0f656029c3db17d14b3acf77f0b1f027005bc0`。独占 QEMU q35，TCG、x86-64、单核、256 MiB，`-cpu max`。SeaBIOS 和 OVMF 各冷启动一次。无网络、无硬盘，只有同一份只读光盘；UEFI 变量在独立临时副本。ISO SHA-256 `356c10b0d66bd250641a933ae003dd8efdd521a3a14b3208d05874c4e899cf63`，虚拟机程序 SHA-256 `d3c1a558ad220e77a4412048c8d96b44f8c2b41c7ad2a4ecfe522a4b122fe067`。

## 复核步骤

`PROCESS_TASKS`、`NATIVE_CONTEXT`、`NATIVE_GATE`、`NATIVE_CLOCK_DIAG`、`NATIVE_WAIT_DIAG`、`NATIVE_HANDLES`、`NATIVE_WAIT_IPC` 置 1，`EARLY_RUN=0`。预检和启动均先核对固件、光盘、三份内建 ELF、开关、QMP 工具和判据的散列。运行器用本地私有路径；启动后仅向维护 TTY 输入固定命令。本记录不含磁盘、镜像、固件变量或全量日志。

```sh
python3 -I -B "$QA/guest/run.py" --check
MERIDIAN_VM_WINDOW=announced python3 -I -B "$QA/guest/run.py" --run
```

两条启动链均依次得到两条时钟记录和一条父子记录，无创建失败、超时、孤儿、迟到或 panic。前两个 PID 只作独立时钟诊断。表中的中断、恢复及换出计数均来自被父项 WAIT 且发送消息的同一子进程；换出指用户定时中断耗尽时间片后确实调度到了另一任务。

| 固件 | 父 / 子 PID | 用户定时中断 | 恢复 | 实际换出 | 子调用 | RECV 唤醒 | WAIT 唤醒 | 光盘读取 B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| SeaBIOS | 3 / 4 | 14 | 14 | 7 | 22 | 1 | 1 | 1058816 |
| OVMF | 3 / 4 | 14 | 14 | 8 | 18 | 1 | 1 | 1181696 |

父进程各调用 9 次，成功收发各 16 B，显式关闭两次；正常退出码 2147483652 一次交付，重复 WAIT 不再交付。维护终端 `threads` 显示已回收 4 个；执行 `sched` 得到 `ABABAB` 和 PASS，再查 `threads` 为 6。Alt+F2、Alt+F1 切换后截图，`shutdown` 正常退出。两边截图仅证明回收和维护界面；同一子进程的抢占结论来自串口。QMP 检查时光盘写操作、写字节、刷盘均为零，前后 ISO 散列相同。

不推断换出位于 SEND 的哪一侧。这里只验证既有固定权限、内建 ELF 的受控双固件组合，不代表任意用户程序、登录会话、真实根卷、持久保存、真机或长期公平性通过。

## 关键串口记录

```text
bios
NATIVE: clock pid=1 timer=5 resumed=5 preempted=2 calls=7 reason=257 elapsed=8
NATIVE: clock pid=2 timer=5 resumed=5 preempted=2 calls=8 reason=257 elapsed=8
NATIVE: wait parent=3 reason=257 exit=2147483652 child=4 calls=9 child-calls=22 wakes=1 result=1 code=2147483652 repeated=1 sent=16 received=16 closes=2 recv-wakes=1 child-timer=14 child-resumed=14 child-preempted=7
uefi
NATIVE: clock pid=1 timer=4 resumed=4 preempted=2 calls=8 reason=257 elapsed=8
NATIVE: clock pid=2 timer=7 resumed=7 preempted=3 calls=11 reason=257 elapsed=9
NATIVE: wait parent=3 reason=257 exit=2147483652 child=4 calls=9 child-calls=18 wakes=1 result=1 code=2147483652 repeated=1 sent=16 received=16 closes=2 recv-wakes=1 child-timer=14 child-resumed=14 child-preempted=8
```

## 完整输出与截图 SHA-256

| 文件 | SHA-256 |
| --- | --- |
| bios serial.log | `b416eec894f9e6c5c57e9de533e172aedce28a14374b1b283aefa492f9cf3286` |
| bios kernel.log | `7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81` |
| bios qmp.log | `d4b58d2d26b3faf89b779fac17b1f8cfbdaa04c6ad0448bd208e7dcae2761788` |
| bios screen.png | `fd0c62282de3a9dd0a4a849d96981f7414a7017758856cc3f63d4866ac00789e` |
| bios results.json | `14fedd62000502e70728c2c5289fe04ab30433855c94b1444bf5cbc306b344a7` |
| uefi serial.log | `d8fc5dff3897d31ac7b7cc765f9e1d7ef496c3dbb01f55dfebbe3caf51b4a7e7` |
| uefi kernel.log | `f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb` |
| uefi qmp.log | `1784fdf99258c9daa32dd8c79b42baced4de715072faab2be12d47bb9d5b5934` |
| uefi screen.png | `4a96db666797602d1bfbddb3dec2ca608bb844c22d907171f0a4f61fc104d465` |
| uefi results.json | `f6970a8fbaa50ad1d4f9ce864b3f4e3d593aa98c42f634e57321e2e1e3d9e39f` |
| 运行总日志 | `3c1835f09eeafe33257c172cefd34a3bf9c66d971def982a5f655e6d1f27c4bc` |
