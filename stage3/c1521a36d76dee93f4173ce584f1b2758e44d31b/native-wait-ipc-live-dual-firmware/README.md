# 3A-2：内置父子进程 WAIT／IPC 双固件来宾回归

2026-12-28（UTC+8，17:18–17:21）。主仓 `c1521a36d76dee93f4173ce584f1b2758e44d31b`，树 `f16479997dbb5ccdb0eedd929311efd347c665f8`。[宿主构建](HOST.md)使用固定工具版本并核对 ISO：20,281,344 B、0444、SHA-256 `7d26f4a37a776e0643b4f4fea4f58d956b7c02735f393d3ba703a57f1910f4b2`。未改主仓，不打标签或 Release。

Linux x86-64 隔离容器、QEMU 10.0.x、q35 TCG、单核、256 MiB。根代理在公告窗口内顺次启动，`-nic none`、无可写磁盘、无客机输入。QMP 每次在 `cont` 前确认 KVM 关闭、网络为空、仅指定只读 Live 光盘、UEFI 另有只读固件及一次性变量副本。两路串口独立记录；末尾用 QMP quit，均已退出。

```sh
python3 -I -B run.py <source-checkout> <existing-QEMU-runtime>
# UEFI 再次运行：在新输出目录复制 run.py，仅删除 -nodefaults，
# 并限制末尾循环为 ('uefi',)，其余参数和校验不变。
```

| 测试 | 结果 |
|---|---|
| SeaBIOS | 通过：`long mode handoff complete`、VBE 与维护提示符；子开销计数 timer/resumed/preempted = 12/12/4 |
| OVMF 首次 | 未通过：带 `-nodefaults` 的组合，75 秒无 COM1/COM2 字节，黑屏，没有进入维护提示符的证据。正常关闭。未断言固件和 ISO 谁导致黑屏 |
| OVMF 复跑 | 通过：唯一配置差异是去掉 `-nodefaults`（使用全新固件变量副本），光盘和断网限制不变；`ExitBootServices complete`、GOP 与维护提示符；子计数 16/16/8 |

两次通过均为父 1、子 2，父 WAIT 阻塞后被唤醒 1 次，收取退出码 2147483650 并复等返回无可收取结果；子→父单向 IPC 发送/接收各 16 B，接收唤醒 1 次及关闭 2 个端点。两档同一子项计数均满足 `timer>0, resumed==timer, 0<preempted<=timer`，证明该内建用户态子进程确实被抢占并恢复，不泛化为一般进程抢占、实时公平性、任意应用或双向服务 IPC。未测试 USB、正式根卷、登录或重启持久化，3A 路线图不变。

```text
Legacy COM1
BIOS: long mode handoff complete
NATIVE: wait parent=1 reason=257 exit=2147483650 child=2 calls=9 child-calls=9 wakes=1 result=1 code=2147483650 repeated=1 sent=16 received=16 closes=2 recv-wakes=1 child-timer=12 child-resumed=12 child-preempted=4
TTY1 OS:/>

UEFI COM1（第二次）
UEFI: ExitBootServices complete
NATIVE: wait parent=1 reason=257 exit=2147483650 child=2 calls=9 child-calls=21 wakes=1 result=1 code=2147483650 repeated=1 sent=16 received=16 closes=2 recv-wakes=1 child-timer=16 child-resumed=16 child-preempted=8
TTY1 OS:/>
```

COM2 通过轮次均见内核日志和两终端就绪，无 late/orphan/timeout/panic。截图：[Legacy 提示符](legacy-tty.png)、[首次 UEFI 黑屏](uefi-initial-no-output.png)、[UEFI 复跑提示符](uefi-tty.png)。截图只证明画面，诊断计数以串口原行为准。

```text
2acd1e691f9c596701c90e4cccb16c42882bbfd25fb7884ce2944ed3d0b992b3  legacy/com1
67a70adfb786cfbf359307eb26a21f277d146a4dacb403fd0507eb1bfd3555b9  legacy/com2
368aa075f28bfdae0fff0494cb975fd693f5995c5bc062002688e445265bc5ac  legacy/qmp
d11a752b19f15086048271ae7df6fabf51a4a00cf3e80324f8f7eb843f236f06  initial-uefi/qmp
c14d4c9781f3957047f103f90cc779f445cf58fbc077b316bba980955e431eee  retry-uefi/com1
609b51232c5c5d61057930d893044bbf7d42a0715b71a80eb43ec6b14fb281c5  retry-uefi/com2
5897312d5ac8b701e02e1afecd9b550ab45b7683c5764b61d9c53abb6fa2e029  retry-uefi/qmp
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  empty logs (all qemu stderr; initial UEFI COM1/COM2)
d3c1a558ad220e77a4412048c8d96b44f8c2b41c7ad2a4ecfe522a4b122fe067  qemu-system-x86_64
fc6d2ea888862e6b26d53fb877ab712324726eb8f44eb6baf076c64a31f1c3fb  bios-256k.bin
624e06de18b4fa535e90db7160d00d3d07d206422b89999bf1e27d920264e4e0  OVMF_CODE_4M.fd
5d2ac383371b408398accee7ec27c8c09ea5b74a0de0ceea6513388b15be5d1e  fresh OVMF_VARS_4M.fd
```
