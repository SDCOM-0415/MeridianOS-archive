# 内核线程：集中发布和资源回收

2026-12-25 UTC。主仓 `72a38efa28a7bd8f46fefb770c903c5823c37aa3`，树 `ac9e9eb49f2025e2a6ce1ad6189d2d4f2ff14434`，父提交 `f6513a1529fc3ac15134c33df1d1d7bafbeaf681`。

任务准备只在私有记录内取得资源，标识、槽位、所属组和栈预算由无分配或回调的内部提交一步登记。创建失败及已退出任务回收共用仅适用于未公开或已脱表资源的清理。现有公开接口、任务身份规则、IPC 授权和原有协作演示不变。

## 宿主与干净构建

Linux x86-64，Rust 1.85.1，Clang/LLD 19.1.7，GCC 14.2.0。真实 scheduler.c、kvmem、slab、sync 和调度策略，由宿主 HAL 提供正常测试上下文。GCC C 侧 UBSan，Clang 独立编译。运行开发夹具（夹具不随本档保存）：`CC=gcc bash run.sh <独立输出路径> fixed`，另以 `CC=clang` 执行，分别编译 TTY 预算开关档。每档准备和回收各 1,138 次，另 2,060 次拒绝；未观察到 ID 过早分配、释放时仍占栈预算或空组仍挂接。基线到候选的内部观察变化由宿主夹具验证，不表示原来在客机能访问半创建任务。

`make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [开关] all check iso usb` 固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 三组独立干净检出通过：
- 默认 Live PE 1,018,880 B；
- 紧凑组合 `RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1` 为 1,030,656 B；
- `IPC_CLOCK_QUERY=1 SERVICE_RETRY_POLICY=1` 为 1,026,560 B。未抬高 1,031,680 B 上限。

## 双固件

06:21:13–25 UTC。SeaBIOS、OVMF 各一次，q35 TCG / 1 CPU / 256 MiB，无网络或数据盘，使用时钟选项构建的只读 ISO，SHA-256 `7a98e916741e3d9ee3e78c1dfe4f2deb68c4c6adf6c6119311dd3528801cf741`。OVMF 变量仅临时写入。基本参数如下，另接两条串口并使用固定固件：

```sh
qemu-system-x86_64 -machine q35,accel=tcg -m 256M -smp 1 -nic none \
  -display none -monitor none -S -qmp stdio -boot strict=on \
  -drive if=none,id=meridianboot,format=raw,readonly=on,file=MeridianOS-x86_64.iso \
  -device ide-cd,bus=ide.0,drive=meridianboot,bootindex=1
```

两次均显示 `SCHED trace=ABABAB reclaimed=2 idle=1 ticks=2`、`SCHED demo PASS`。`ps` 确认线程回收。随后 IPC 时钟取消、重开时取得 worker 回执、只消费一次，第二次取消也只收一次，最终 idle。QMP 截图后正常关机，两次退出码 0，光盘写字节/写操作/flush 都为 0。[SeaBIOS](seabios.png) / [OVMF](ovmf.png)。

这只是内核工作线程的回归；未运行普通用户程序、真实根卷或持久账户，不能闭合 3A。

## 完整日志 SHA-256

```text
201b69b96876585e713760e49be7f3c65ecda038c0c26aae76a7a29e7ea818e3  default.log
f5aaf907a11cde3dbc4946abe529a0d9ec473e89c13e5b5757e3a833bbe157e9  tight.log
0a28a1f5b9ededeab824c327ef2c363564c52a46ebb21560a4e2804455c52977  clock.log
c5bf0d02f4ca573eae5c395ff42ffe98de1492a3552f34ab6879e06843ea7ffa  host-gcc.log
ce0e675035035ffc856a6c58479d05b7bdb6e2212d5df916ed687115abfe52a3  host-clang.log
da3db0537349f38ea2302a7dc19559bdd392b2af0d2363c2c5103b06a3a754f3  preflight.log
49a4bf4ed131a754f77719498e80966bd1e53839630f46a74de83a8100011075  guest.log
fd56f033c7e4cb17cd1dfdd8dfb32a71b06c0c85eac94f8349934cbc6a873981  live-evidence/bios/serial.log
2fc3cb47834c75ddb326ccb3a0f03cb02c426d4583aeb91f622ce1eb1cbbdfa7  live-evidence/uefi/serial.log
4b5a58221018d05645b19b6dfbedbb83ad3a21f4a276ec829b3523740ad1c214  seabios.png
ce4b0e0c103ead99d06966ee3c9a7edb5be52ced6094c01fdc98e8dbac774ac0  ovmf.png
```
