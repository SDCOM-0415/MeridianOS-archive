# 内建父子进程：对端未显式关闭即正常退出

2026-12-28，09:17–09:18（UTC+8）。主仓提交见本目录名，基线 `9a0100d69afee11bae4cf81d4938e141d0754970`、实测树 `7eb1b1a240125e07407db95cef37cd91fd572bb3`。隔离 x86-64 Linux 容器，QEMU 10.0.13、q35、1 vCPU、256 MiB，无网络、无宿主盘；无 KVM，QMP 验证两个固件均为 TCG。SeaBIOS 用临时 BIOS raw 副本，OVMF 用临时 ESP 和配套变量副本，另附受控 virtio 临时盘。定向测试结束逐字节核对测试盘未改变。

使用 Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03 和由 Make 校验的 11 项固定工具（`f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`）。在基线干净检出应用该树对应的四文件补丁后构建；从正式提交干净检出可直接跑以下命令。测试启动包装器仅指定 QEMU 固件搜索路径，常规的 `PATH`、`OVMF_CODE`、`OVMF_VARS` 使用本机真实工具及匹配固件。

```sh
make -j4 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_WAIT_DIAG=1 \
  NATIVE_HANDLES=1 NATIVE_WAIT_IPC=1 NATIVE_WAIT_IPC_EXIT=1 all
PYTHONPATH="$PWD/build/meridian-tools/f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da/scripts" \
  python3 -B <存档的 qa-implicit.py>
```

**实际来宾 4/4。** 每个固件各冷启动和 QMP 重置一次。子项没有发消息，未显式 CLOSE；每轮父项的阻塞接收被实际唤醒一次。来宾断言其结果为 CLOSED（13）和零值、64 B 缓冲区逐字节不变，随后关闭自己的接收端并立即收取同一子项的完整退出码。重复 WAIT 返回无记录。两条启动链均正常进入维护 TTY，未观测创建失败、等待错误、超时、迟到或孤儿。串口证据如下：

```text
UEFI cold PASS: NATIVE: wait parent=1 reason=257 exit=2147483650 child=2 calls=9 child-calls=16 wakes=0 result=1 code=2147483650 repeated=1 sent=0 received=0 closes=1 recv-wakes=1 child-timer=8 child-resumed=8 child-preempted=4
UEFI reset PASS: NATIVE: wait parent=1 reason=257 exit=2147483650 child=2 calls=9 child-calls=16 wakes=0 result=1 code=2147483650 repeated=1 sent=0 received=0 closes=1 recv-wakes=1 child-timer=8 child-resumed=8 child-preempted=4
BIOS cold PASS: NATIVE: wait parent=1 reason=257 exit=2147483650 child=2 calls=9 child-calls=15 wakes=0 result=1 code=2147483650 repeated=1 sent=0 received=0 closes=1 recv-wakes=1 child-timer=7 child-resumed=7 child-preempted=3
BIOS reset PASS: NATIVE: wait parent=1 reason=257 exit=2147483650 child=2 calls=9 child-calls=14 wakes=0 result=1 code=2147483650 repeated=1 sent=0 received=0 closes=1 recv-wakes=1 child-timer=7 child-resumed=7 child-preempted=3
```

实际 QMP 截图：[SeaBIOS](bios.png) 和 [OVMF](uefi.png)，显示诊断完成后进入维护 TTY。CLOSED、实际唤醒和退出信息以串口为准。此批未跑完整标准 smoke，只跑定向测试。独立静态矩阵 10 次 `all check iso usb`；默认、无通道、旧消息档 6+8+8 件字节不变，专档及回切字节可复现。未验收一般进程/真实系统服务、登录、持久 HOME 或真实根卷，不勾路线图。

全量日志、实际测试驱动和产物 SHA-256（不收原始日志或二进制镜像）：

```text
89dc1b8e6a86beb516aeaeb97e92a9e60cf89b23aeb2baa9615e1ac34e422117  build.log
02e10b9280b53fbf2e25047df57e4bc98c707dd076bd0f68eaa916a064b6b3d4  scoped.log
9cf2093b013bb0827f6c06f2cf1f6b7e4413b8f30c75980777c941ca70dbb48a  qa-implicit.py
d3406c8cf4ddef5b92a46b4e6d3b561229fbfcebabafceb108e83d1596363428  build/scoped/uefi-serial.log
95537846744ec997af9ac48c39f2ab71b3f1ec72f708f743739641b5281f3766  build/scoped/uefi-kernel.log
ab06dea9dd4b7e5ba834a536d29843f252a9fe1731c63c6f5c662250ac34be4c  build/scoped/uefi-qmp.log
5e0f9ef2f97891dec61b995b290fac36a4f8984e4a2286fd74a4b8d8383468dc  build/scoped/uefi-stderr.log
7e76bd237106b2316d1effd6a912e1ffc10d30dfe76c497036ae6887eda44feb  build/scoped/bios-serial.log
841067dc6c6448999738826f1e09a61fe8c5967d987931cbaecaf6223b7c2a66  build/scoped/bios-kernel.log
dae54ad268a3acf2602a72fb9ff362958c776ce464f0ed262b4269af74499c72  build/scoped/bios-qmp.log
5e0f9ef2f97891dec61b995b290fac36a4f8984e4a2286fd74a4b8d8383468dc  build/scoped/bios-stderr.log
8e8906f490b04e9d7b9dadf75ce18a9fa9c21a495a3477db6671443004c6c26e  build/esp/EFI/BOOT/BOOTX64.EFI
2e7b8f3aa636f26d8b92e4bc2cbe98561477e9e2e2c4ab2604bc095cee943dbe  build/meridian-bios.img
df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597  build/virtio-test.img
059917169923ce76d00a0ba7a35ef3a3f052268c12a6a66955288539347a25db  curated/uefi.png
30cc99edd264f7e0b4717d6fef4b383daff32e8866ad03a70af604c7dd9583b5  curated/bios.png
```
