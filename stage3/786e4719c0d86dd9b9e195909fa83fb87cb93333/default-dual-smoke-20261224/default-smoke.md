# 3A：默认配置的原版 SeaBIOS / OVMF 启动回归

**两条普通启动链均通过，每种固件只启动一台客机，各完成冷启和一次原脚本复位。** 2026-12-24 UTC，[主仓 786e471](https://github.com/KSL-SERVER/MeridianOS/commit/786e4719c0d86dd9b9e195909fa83fb87cb93333)（`786e4719c0d86dd9b9e195909fa83fb87cb93333`），本地冻结提交 `cc370b6f6f8ff5d26327761b6b0fe315193be331`，同树 `04be2c8bed5a4b0d21ba279c51b0a70678f59e0c`。使用同树双净构建 A 的普通镜像，不是 Live、ISO、USB 或安装测试。

## 复核条件

- 独立 Debian 13 x86-64 容器；QEMU 10.0.13、SeaBIOS 1.16.3、OVMF 2025.02。全程同一独占锁。Q35、TCG（QMP 已核）、1 vCPU、256 MiB，`-nic none -monitor none -display none -qmp stdio`，不接真盘。18:27:44 离线预检，核对源码、产物、固件、[固定工具](https://github.com/SDCOM-0415/MeridianOS-archive/blob/f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da/scripts/qemu.py)及参数，未在预检启动。
- 18:29:03–36 串行执行下列两目标，首错即止，未补跑。`-o` 冻结已校验的依赖；每个目标的 `make -n` 只列出 `python3 -B <固定脚本> --build build [--firmware bios] smoke`，UEFI 使用脚本默认值。没有下载、重建或更改源码。

```sh
pin=f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da
for target in smoke-bios smoke-uefi; do
  nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
    -o build/esp/EFI/BOOT/BOOTX64.EFI -o build/meridian-bios.img -o build/virtio-test.img \
    -o "build/meridian-tools/$pin/scripts/qemu.py" "$target" || exit 1
done
```

- 仅仓外启动代理补固定固件目录 `-L`，校验实际参数与预检模板一致（仅替换新私有临时根）。原脚本的 QMP 请求及回复逐字节透传；终止前各加一次只读 `query-blockstats`，均取得尾值。没有额外输入或暂停。启动盘均走 IDE，SeaBIOS 用 1 MiB BIOS 副本，OVMF 用普通 ESP 临时副本、只读 CODE 和私有 VARS。唯一测试盘为每台独立、按固定标记生成的 2 MiB 传统 Virtio 副本。

## 启动和实帧

| 固件 | 运行时段 UTC | 冷启 / 复位就绪耗时 | 控制台 | PIT ticks |
|---|---|---|---|---|
| SeaBIOS | 18:29:04–14 | 1.687 / 2.043 s | VBE 1024×768 | 278、316、494 |
| OVMF | 18:29:16–35 | 7.426 / 5.489 s | GOP 1280×800 | 284、321、497 |

- 日志分别见 `PASS: BIOS/cold boot/reset`、`PASS: UEFI/cold boot/reset`。两次启动均见内存自测、6 个 PCI 功能与键盘就绪。每机两轮 `SCHED trace=ABABAB reclaimed=2`，最终 `SCHED cooperative reclaimed=4`。PS/2、COM1、原始模式 `RAW byte=0x03`、Ctrl+C、回显开关、TTY1 的 /WIN 与 TTY2 的 /TMP 隔离均通过。
- 每机自动核验 7 次 QMP 实际显示，两个终端的未完成输入各自切回后整帧一致，终端间画面不同。每机另核对两张无损 PNG，TTY1 显示调度和磁盘恢复通过，TTY2 显示 `pwd` 返回 /TMP。实帧只记摘要。
- 原脚本复位后执行 `fault`；两机均仅在内核通道见预期 #UD，vector 6、error 0、RIP 0x207de0，经映射表核到 `os_test_exception`，随后 `PANIC: unhandled x86-64 exception`。这是受控故障停机，不是故障恢复。

## 分设备计数

QMP 原始请求 34、40 分别位于 `disk` 前后；尾值在复位、受控故障后和 QEMU 退出前取得。表中均为累计值，非三次相加。

| 设备 | 读字节：前 / 后 / 尾 | 写字节：前 / 后 / 尾 | 写操作：前 / 后 / 尾 | flush：前 / 后 / 尾 |
|---|---|---|---|---|
| BIOS 启动盘 | 493056 / 493056 / 986112 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| UEFI 启动盘 | 570880 / 571904 / 1142784 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 每台合成测试盘 | 2048 / 4096 / 6144 | 0 / 1024 / 1024 | 0 / 2 / 2 | 0 / 0 / 0 |
| UEFI pflash0 CODE | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| UEFI pflash1 VARS | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |

- 两机均见 `VIRTIO-BLK: PASS lba=2 bytes=512 write/read/compare/restore`。结合固定代码与来宾报告，LBA 2 写入再恢复；区间增量为读 4 次 2,048 B、写 2 次 1,024 B，`wr_highest_offset` 为 0 / 1536 / 1536。QMP 累计量本身不记录逐笔 LBA。退出后逐字节核对整张测试盘以及 BIOS 副本或 ESP 中普通 PE，均与原件相同。
- **私有 VARS 有变化。** pflash1 虽报告写次数和写字节均为零，`wr_highest_offset` 却为 6144 / 6144 / 8192；副本 SHA-256 由 `5d2ac383…` 变为 `60708904…`，不可据零计数宣称固件未写。原始 VARS 模板和只读 CODE 摘要未变。没有逐笔固件写入跟踪。
- 结束后验证原构建输入和成品未变，QEMU 进程及客机临时目录均为 0，独占锁已释放且可重新取得。[运行、参数、旁录、实帧及输入摘要](default-smoke-sha256.tsv)。未测 KVM、真机、长期负载或其他模块组合；不据此关闭整个 3A。
