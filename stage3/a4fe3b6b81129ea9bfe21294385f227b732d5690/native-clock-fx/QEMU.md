# 双进程浮点现场诊断：SeaBIOS / OVMF 实际来宾

2026-12-28，主仓 `a4fe3b6b81129ea9bfe21294385f227b732d5690`（树 `f2e15836d7edca0abc0bf3c78057c79740a6bd39`）。根代理独占运行。Linux 隔离容器、QEMU 10.0.13 TCG（QMP 确认 KVM 未启用）、q35、1 vCPU、256 MiB、无网络。两种固件均使用私有临时镜像，Virtio 仅为固定脚本校验过的临时测试盘；不连接部署 ROOT 或 HOME。

- 受测组合：`REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798416000 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_CLOCK_DIAG=1 NATIVE_CLOCK_FX=1`，执行 `make all check iso usb`，见同批宿主记录。
- 在已构建的源码树使用该构建目录内经 Makefile 校验过的存档脚本，提交固定为 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。设定匹配的 OVMF 4 MiB CODE/VARS 及 `QEMU` 指向同一临时固件环境的启动器后运行：

```sh
PYTHONPATH="$BUILD/meridian-tools/f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da/scripts" \
  MRD_FX_BUILD="$BUILD" MRD_FX_OUT="$OUT" python3 -B clock-fx-scoped.py
```

两种固件各完成冷启动与 QMP 复位，4/4。每次分别有两个非零 PID，校验初进状态，建立各自不同的 x87、MXCSR 和全部 16 个 XMM 标记，在每次成功查询后复核，正常退出。每 PID 硬件定时中断 4–5 次，全部恢复；标记有效窗口内均有 2–3 次实际任务切换，且每轮对方 PID 互指，证明两者执行回合交错，不要求每次任务切换直接交给对方。首次脚本调用未设置匹配的 OVMF 路径，在宿主检查阶段退出，未启动任何来宾；配置后完成全部四次。串口取证为同次实测。两张 PNG 只证实同次冷启动到维护 TTY，不展示诊断寄存器或冒充普通用户会话。

- [SeaBIOS 冷启动](bios-cold.png)
- [OVMF 冷启动](uefi-cold.png)

```text
UEFI cold PASS: NATIVE: clock pid=1 timer=5 resumed=5 preempted=2 calls=7 reason=257 elapsed=8 fx=checked fx-switches=2 fx-peer=2
UEFI cold PASS: NATIVE: clock pid=2 timer=5 resumed=5 preempted=2 calls=10 reason=257 elapsed=8 fx=checked fx-switches=2 fx-peer=1
UEFI reset PASS: NATIVE: clock pid=1 timer=4 resumed=4 preempted=2 calls=9 reason=257 elapsed=8 fx=checked fx-switches=2 fx-peer=2
UEFI reset PASS: NATIVE: clock pid=2 timer=5 resumed=5 preempted=3 calls=10 reason=257 elapsed=10 fx=checked fx-switches=3 fx-peer=1
BIOS cold PASS: NATIVE: clock pid=1 timer=4 resumed=4 preempted=2 calls=9 reason=257 elapsed=8 fx=checked fx-switches=2 fx-peer=2
BIOS cold PASS: NATIVE: clock pid=2 timer=5 resumed=5 preempted=2 calls=8 reason=257 elapsed=8 fx=checked fx-switches=2 fx-peer=1
BIOS reset PASS: NATIVE: clock pid=1 timer=4 resumed=4 preempted=2 calls=10 reason=257 elapsed=8 fx=checked fx-switches=2 fx-peer=2
BIOS reset PASS: NATIVE: clock pid=2 timer=5 resumed=5 preempted=2 calls=7 reason=257 elapsed=8 fx=checked fx-switches=2 fx-peer=1
```

未验收独立普通用户进程、CPU 真机、AVX、安装根卷切换、启动系统服务、普通账户登录或 HOME 持久化，不勾选路线图。

## SHA-256

```text
3b4f3588dfcec8dd0845d643e28a718809e2d73f8b26c538cc1f52047264de78  root-guest-setup.log
1f9149208f24fa35ed951288c3e09428f70159f234afe980353cd7033a75e996  root-guest.log
d6bc558381714c4d2ac8ea4c32430113f8f9e443c16313fe18fa22face0d42fe  root-guest/uefi-serial.log
95537846744ec997af9ac48c39f2ab71b3f1ec72f708f743739641b5281f3766  root-guest/uefi-kernel.log
e14c3c3ce2758b976fb1d5b976853c762312ef0b328823df814dd3d55c7cfbcf  root-guest/uefi-qmp.log
132aba8d0d682fa533443e557bd994d8331740ea20cf397f2c3672b819836006  root-guest/uefi-stderr.log
f7d6c2207b6f0269eb1eff55242621b01451b756bbc67b45b29beaefc814c79e  root-guest/bios-serial.log
841067dc6c6448999738826f1e09a61fe8c5967d987931cbaecaf6223b7c2a66  root-guest/bios-kernel.log
cfccac834b0de38d1de214571e251ecd27d2b588edeed461e3b332654dc5bad4  root-guest/bios-qmp.log
132aba8d0d682fa533443e557bd994d8331740ea20cf397f2c3672b819836006  root-guest/bios-stderr.log
c09ebbe36969c764cf2a8707f97c5ae11c0b6301dadc33261dec6552367ad2f6  bios-cold.png
c97207aacbf23d29a102b49cf4934e849d7dd4000cb5145d2ba63f1c58da4871  uefi-cold.png
6cd07bd640503cd3f87e6c12c5e17d79a9e32773f6ed20584824e862a028bb34  clock-fx-scoped.py
9f6a6750e4c39de780d481b5e5d442a763c82154a56527c0ed3ea1c706e6e892  build/esp/EFI/BOOT/BOOTX64.EFI
c99a1f13dc2c6426876a016aedd482ff84bd7fc12163322559a03329a48b3a6d  build/meridian-bios.img
```
