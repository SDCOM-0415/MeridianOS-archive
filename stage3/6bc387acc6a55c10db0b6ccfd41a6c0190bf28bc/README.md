# Meridian OS 3A-4：非关键服务的纯重试时机策略

正式父 `43419f21f6aa3c63ab403f061d9b9131ed0ad066` / tree `03c658c717c53e0870b8cb1a6bcc867019cab7e1`。本地候选 `0826d55d639aaa9e93d897e7774482cf2fb769d6` / tree `a9ea2fc2488523bde9cb87a7cacb61c9bd16c483`，未推送。固定 Clang/LLD、Rust、NASM、QEMU 版本见 records/environment.log；实际双固件为单核、256 MiB、Q35 TCG，未验真机。

## 边界与结果

- `SERVICE_RETRY_POLICY=1` 独立可选，默认关闭。调用方每个绑定持有一个 96 B 的状态值，只传固定配置、明确非回绕单调 tick、代次与数据通知。最多三个建议时刻；冷却和滚动窗边界按经过时间计算。只在显式 POLL 满足两项约束时给一次带序号建议并消费一个预算，正常完成/取消/确认健康不会退款或清掉过去建议。旧代次、晚建议结果、序号耗尽或回拨均拒绝并保留原状态，关键项只报告。区分活跃项故障与建议结果的输入，不把迟到建议失败误当活跃项新故障。
- 策略**不**读取 PIT、不调度/启动/等待进程或线程、不注册定时器、不连凭据、账号、磁盘、S3-MOD、登录路径或用户态。建议不是授权、执行或恢复。原 Shell 不新增命令，S3-INIT-3 不勾整项。
- 精确生产 Rust 对象配 C 的 ASan/UBSan 实测 49060 次状态断言，含 16000 个独立参考模型窗口与两个调用方状态。保留首次宿主 C 宏错误（只改外部驱动）。
- SeaBIOS、OVMF 各用 COM1/PS/2 重放相同的**合成**输入（如 700004、700005、700034、700035），文本字节完全一致。原 TTY `ticks` 另外观测**实际** PIT 走势：BIOS 14→32→129、OVMF 13→36→141；PIT 未进入纯策略。两夹具来宾没有数据盘，光盘摘要不变，操作窗口无光盘额外 I/O、写/flush 为零。首次展开测试夹具 1032192 B 超 BIOS 上限 512 B，完整初次 patch/log 保留；改为表驱动夹具 1028096 B，断言/产品树未弱化。
- 父、默认、启用、连依赖计划裁剪四组独立干净 all/check/iso/usb；默认普通 PE 477696 B、Live 1020928 B（余 10752），与父机器码/布局相同，只差 CodeView 与嵌入普通校验和。启用 1025536 B（原限 1031680，余 6144）；裁剪 1006592 B。20 个实际介质载荷。16 个原版 BIOS/UEFI ISO/USB 冷启及 4 个原版 smoke；旧 smoke 的合成盘可逆写后复原不是专项只读结论的一部分。

## 复验

1. 精确父和候选使用固定已核工具缓存、独立 BUILD，以 `make -j3 BUILD=... [SERVICE_RETRY_POLICY=1|SERVICE_PLAN=0 SERVICE_RETRY_POLICY=0] all check` 和 `make -j2 BUILD=... [...] iso usb`；使用 scripts/compare-pe.py 与 scripts/verify-media.sh。可用 `make BUILD=... QEMU_ACCEL=tcg [...] smoke-bios` 和 `smoke-uefi` 复跑原版。
2. 宿主以候选源编译 `rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=2 src/kernel/service_retry.rs -o retry-host-rust.o`，连接 `cc -std=c17 -Wall -Wextra -Werror -g -fsanitize=address,undefined -Iinclude scripts/host.c retry-host-rust.o -o retry-host`，运行 `ASAN_OPTIONS=detect_leaks=0 ./retry-host`。
3. 仅对独立的相同源码树用 scripts/fixture.py scripts/fixture.inc 加外置测试入口，以 `SERVICE_RETRY_POLICY=1` 建 all iso；`python3 scripts/guest.py <夹具BUILD> <输出目录> <bios|uefi>` 。原版用 `python3 scripts/boot.py <记录目录> <固件> <BUILD> <parent|default|enabled|plan-cut> <iso|usb>`；正式镜像从未内嵌测试入口。
4. 解包运行 `sha256sum -c SHA256SUMS`、`python3 scripts/audit.py .`。真实帧由 QMP 捕获，无人工绘制；路径占位符系脱敏而非复验要求。
