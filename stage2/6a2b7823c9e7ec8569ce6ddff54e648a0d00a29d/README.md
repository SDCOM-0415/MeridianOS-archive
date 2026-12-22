# VMware SATA：识别成功但安装目标不可用（2026-12-22）

- 主仓：`6a2b7823c9e7ec8569ce6ddff54e648a0d00a29d`；驱动提交 `df5455c9f5fdc713a8bc11abbe8663864511621a`；对照 v0.1.7（`38dea80b67fcd0f0ac7519e04f036de23687edf5`）。
- 环境：独立 Debian 13 x86-64 容器，QEMU 10.0.13 / TCG、q35 ICH9 AHCI，SeaBIOS 与 OVMF；clang 19.1.7、Rust 1.85.1。目标和对照盘均为隔离稀疏文件，未挂载宿主磁盘，未使用 VMware、Codespace/KVM、日常 CI。
- 维护者实测能列出 10,240 MiB 的 VMware Virtual SATA Hard Drive，但向导显示「无法读写」。未上传原始截图，未取得 VMware 来宾串口诊断。

## 证据与修复范围

- 首个 IDENTIFY 已成功，否则拿不到型号与容量。「无法读写」是 I/O 错误状态，不是无 FLUSH、容量不合格或要求预先清盘；此时尚未写盘。
- v0.1.6 在开始安装后复核 ATA 身份并扫描多扇区；v0.1.7 的复核和布局读取提前到列目标时，包括 36、33 扇区批量读取和其他单扇区探测。现有码路径和历史症状说明要查后续 ATA 请求，不足以确认 VMware 上具体是哪一条指令，或认定多扇区是唯一原因。
- 对 VMware 控制器或对应磁盘型号使用单扇区 DMA；仅当 IDENTIFY 的 28 位容量等于完整容量并可寻址全盘时使用 DMA28，其余保持 DMA48。补齐 ATA 设备寄存器、空闲端口的唤醒与任务文件的有界等待。真实设备错误、超时、异常链路、短 DMA 仍拒绝安装，不改确认、身份核验、写后读回与刷盘规则；失败信息不记录扇区内容。
- 空白 SATA 目标不是语言设置盘；安装之前仅临时切换，所选语言随成功安装而持久化。
- 定稿的未标记 dev 构建通过 make all check iso（23 项 Python 测试与宿主二进制测试）；make smoke 双固件通过，含 Virtio 读写回归。QEMU 下两条光盘启动链都将 10 GiB SATA 盘走完兼容路径的双确认安装，移除光盘后两次冷启，所选语言和写入文件均保留；普通 AHCI 双链另测 128 MiB 非空盘。模拟控制器的 10 项 ASan/UBSan 用例通过，其中多扇区拒绝是显式故障注入，不是 VMware 复现；QEMU 注入 LBA34 EIO 后型号仍能识别、盘不可选，目标盘和对照盘及 ISO 校验均未变化。

## 重跑

配置匹配的 QEMU、OVMF 以及编译工具后：

```sh
make -j4 all check iso
make smoke
for pair in 'bios zh-CN' 'uefi zh-TW'; do
    set -- $pair
    python3 -B /path/to/test_sata_install.py --build build --tools "$(make -s tools-dir)" \
        --out "/tmp/sata-$1" --firmware "$1" --language "$2" --input serial \
        --case blank --profile vmware-model
done
python3 -B /path/to/test_sata_install.py --build build --tools "$(make -s tools-dir)" \
    --out /tmp/sata-eio --firmware bios --language en --input serial --size 128 \
    --case read-error --profile vmware-model
cc -std=c17 -O2 -Wall -Wextra -Werror -fsanitize=address,undefined \
    -fno-sanitize-recover=all -I. -Iinclude /path/to/ahci-driver-test.c -o /tmp/ahci-test
ASAN_OPTIONS=detect_leaks=0 /tmp/ahci-test
```

- `baseline-logs.tgz`：旧版对照构建与 QEMU 检查；旧版在 QEMU 仍可安装，同名型号不会把控制器变成 VMware。
- `verification-logs.tgz`：最终构建与检查，每次安装和断开介质后的 COM1、COM2、QMP、stderr，以及重复冷启动的文件/语言证据。图片为实际 QEMU 屏幕输出。
- 维护者复测请使用本提交构建的 ISO、隔离的 10 GiB SATA 目标和原有固件。走完双确认后移除 ISO 冷启动。若仍不能选择，请留第一串口启动日志与第二串口向导日志，优先查看第一条 AHCI 错误的 ATA opcode、LBA、count、PRDBC、TFD/IS/SERR/CI/SSTS。

未发版，未推 tag。

环境备注：宿主模拟首轮的 LeakSanitizer 在 ptrace 下不能运行，保留其失败输出；随后仅关闭泄漏检测，AddressSanitizer 和 UndefinedBehaviorSanitizer 仍启用。首次对比了不同版本字符串（v0.1.7 与 dev）的 PE，字节并不一致；因此又用定稿的 dev ISO 独立完成了 10 GiB 的两条安装链，归档截图取自这次复测。
