# 3A-1 · 可信内核工作线程限时 join

**2026-12-24 UTC，单核增量验证通过。** 不代表 S3-SCHED、S3-TIME 或整个 3A 通过。没有改默认配置、引导、Shell 或用户态。

- 实测本地提交 `3ec698a1e7112144aba241395b9a0afc3cfdb06f`，树 `5735e5c0a702ff2a1064d53a0bcb54926485e210`，父版 `f93781b30445c609c0c19268be6288d7e54acfdb`。主仓 `11b7fd025356b682b4e507009126e291b3e5e5ad` 相对该父版只新增 AGENTS.md 一行归档规则；此处不把候选结果冒充移植或合并后的复测。
- Debian 13 x86-64 临时容器，Clang/LLD 19.1.7、Rust 1.85.1、GCC 14.2、NASM 2.16.03、xorriso 1.5.6。使用已有 GitHub Raw 缓存，`make tools` 核验固定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的 11 项输入。QEMU 10.0.13，Q35 TCG，1 vCPU / 256 MiB，SeaBIOS 和 OVMF，禁网，临时盘。
- `os_thread_join_until_v1` 使用绝对单调 tick；已退出、未被占用者可立即回收，活动目标可用 0 检查。阻塞后到期与退出同 tick 判超时，否则先退出保留独占回收权。超时同时撤销双向关联，不终止目标，不代表其参数可释放。无限等待与旧 API 同路。未提供强制终止、通用死锁恢复、优先级继承或实时保证。

## 结果

- 干净构建、原有 5 个宿主程序和 23 项 Python 测试通过。初版 Live 增至 1,022,464 B；复用队列字段并减少重复内联后，描述符仍 232 B，普通 PE 477,696 B、默认 Live 1,020,928 B，与父版同尺寸。GPT_COPY_DIAG=1 MBR_CHAIN_DIAG=1 组合 Live 1,031,168 B，低于原限制 512 B；此组合只做构建和宿主回归。
- C 调度器和 Rust 策略/同步代码配宿主 HAL。定向验证覆盖抢占、可修复锁、等待环、竞争回收、超时后先复用、满载回收及时间饱和。权重与选槽和实测父版一致；clock.rs 另测墙钟跳变。182.007 秒压力回收 17,486,032 个工作线程，余 1 个常驻 idle 栈、0 工作堆块。
- 原版 smoke 两组均通过，包括冷启和复位、两次 sched、临时盘写入还原、预期测试异常。默认 Live ISO 和 USB 两固件共 4 组通过。另两组外置专用调用方只替换 main.c 目标，其他 77 个目标字节相同。每组 805 个断言，含三次 126 线程满载和真实 PIT 抢占，回收 392 个，空闲页恢复至 BIOS 64,361、UEFI 52,386。Live 及专用镜像这 6 组 QMP 启动盘与测试盘均无写入或 flush。共 8/8 组通过，34 张 QMP 显存截图核验后本补充只保留关键日志、完整日志摘要和结论，不再附图。没有真机或多核验证。
- **保留失败**：首次宿主模型在 LeakSanitizer 的进程跟踪阶段退出 1。复测只对 C 使用 ASan/UBSan，关闭 LeakSanitizer，另核资源计数和客体页数；不声称 Rust 插桩或 LSan 通过。首轮 182.050 秒宿主压力有 PASS，外层退出 0，但异步 tee 未写全退出尾行；保留摘要并改直接写日志复测。

## 实际命令与证据

在各自独立检出运行。外置夹具不写回产品；以下是执行记录，不代表本目录附带脚本、镜像或完整日志。

```text
make --no-print-directory -j2 VERSION=dev tools
make --no-print-directory -j2 VERSION=dev all check iso usb
make --no-print-directory -j2 VERSION=dev GPT_COPY_DIAG=1 MBR_CHAIN_DIAG=1 tools
make --no-print-directory -j2 VERSION=dev GPT_COPY_DIAG=1 MBR_CHAIN_DIAG=1 all check iso usb
bash tests/host.sh host-clean clean
bash tests/selection.sh weights-clean clean
bash tests/edges.sh edges
bash tests/chains.sh chains
bash tests/clock-bridge.sh clock-bridge
bash tests/soak.sh soak-direct
bash tests/assemble-probe.sh probe-1
make --no-print-directory VERSION=dev smoke-bios
make --no-print-directory VERSION=dev smoke-uefi
SCHED_GUEST_WINDOW=approved python3 -B tests/guests.py run1 bios:ordinary uefi:ordinary bios:smoke uefi:smoke bios:iso uefi:iso bios:usb uefi:usb
```

最后一条为独占窗口命令，含上面两条 smoke。关键段见 key.log，完整日志的原始 SHA-256 与所属测试结论见 raw.tsv，分项结果不视为对单一日志文件的独立测试。SHA256SUMS 只覆盖本目录交付文件。
