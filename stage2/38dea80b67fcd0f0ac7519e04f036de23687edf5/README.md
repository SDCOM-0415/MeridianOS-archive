# QMP 冒烟超时复测（2026-12-21）

- 主仓提交：`38dea80b67fcd0f0ac7519e04f036de23687edf5`；实测 Git tree：`db405a96b9d0799ed0698cf7a00eff76c154d6e7`。
- 工具从 GitHub Raw 固定提交 `287a97ff020112fcc0d9daf0655900d7970def77` 获取，Makefile 对下载清单逐文件校验 SHA-256。
- 测试环境：本项目的独立 Debian 13 x86-64 容器，QEMU 10.0.13 + SeaBIOS/OVMF，Clang 19.1.7、Rust 1.85.1、Python 3.12.16。无 `/dev/kvm`，QMP 实测为 TCG。未连接 Codespace、未运行 CI、未发版、未创建标签。

## 结论与证据

- 维护者的 KVM 复测（`2e3a9b8`）确认双固件 ISO 冷启动成功；提供的 `QMP response timed out` 缺少具体命令，不能从现有信息确定发生点或认定是 KVM 缺陷。
- 两版（`d79dfca` 和 `2e3a9b8`）各做两轮完整双固件 smoke，容器内均通过。两版 `qemu.py` 的 SHA-256 完全一致（`4cb39f92e41fdc3bee1e7160802a77c799f10e55eb834bc3b39eb339a1da30d3`）。`smoke-uefi` 启动独立 EFI，不使用 ISO 的 BIOS 暂存链；两版对应的独立 EFI 同为 216064 字节，比较只发现 PE 时间戳/调试元数据差异。没有证据支持“本次 ISO 修复使 UEFI 客体变大、启动变慢”。
- 向真实 QEMU 进程注入 6.5 秒宿主暂停（SIGSTOP/SIGCONT）：旧脚本在 `query-kvm` 得到相同的 5 秒 QMP 超时报错；这重现了失败机制，不代表已经复现原 Codespace 的具体触发源。
- 修复仅动测试工具：通过 `-S` 将 QMP 握手和固件启动分开；普通命令等待 15 秒，握手、启停与截图等关键命令等待 30 秒；异步事件、碎片或无关编号回复不重置截止时间。保留全部客体断言，不自动重发按键或重启。QMP 记录命令、响应耗时和事件；客体冷启动与复位就绪单独记录。
- `make -j4 all check iso` 成功（23 项 Python 单测及宿主二进制测试均通过）；连续 4 轮 `make smoke`，每轮 UEFI 与 Legacy BIOS 都通过冷启动和重启后的完整断言。对定稿分别在 UEFI 的 `query-kvm`、BIOS 的 `system_reset` 注入 6.5 秒暂停，两次仍完整通过。

## 重跑

在相应主仓提交检出中运行（配置与本机匹配的 QEMU/OVMF）：

```sh
make tools
make -j4 all check iso
bash /path/to/run-smoke-rounds.sh "$PWD" /tmp/smoke-logs 4
python3 -B /path/to/repro-delay.py "$(make -s tools-dir)" build uefi query-kvm
python3 -B /path/to/repro-delay.py "$(make -s tools-dir)" build bios system_reset
```

- `baseline-logs.tgz`：修复前各两轮 smoke、构建和比较日志、故障注入失败堆栈、初版诊断日志。
- `validation-logs.tgz`：干净构建、检查、双固件逐轮完整 smoke、宿主暂停复测；含 QMP、COM1、COM2、stderr、加速方式记录。
- `uefi.png`（OVMF/GOP 1280×800）、`bios.png`（SeaBIOS/VBE 1024×768）：真实 QMP 扫描输出，经 PNG 无损转换。
- `compare-uefi-pe.py`、`repro-delay.py`、`run-smoke-rounds.sh`：复现实验工具，不进入主仓。

未验证 Codespace/真实 KVM；本次不声称已确认维护者机器上超时的具体位置。若仍失败，以 `build/qemu-qmp.log` 中的命令和时延、`build/qemu-serial.log` 和 stderr 交叉定位。
