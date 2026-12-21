# 电源操作：Legacy BIOS / UEFI 复位与关机

- 日期：2026-12-21（UTC+08:00）。
- 主仓提交 `5e06757e4693400706c728d8dc42d585320aeaeb`，验证树 `5e99c2ad2b9e3fefae1143822d6d4f8572e9bf7e`（本地提交 `df1e649ae7b4128930aa58277df84825128c9aae`）。
- 自有 Debian 13 x86-64 容器，QEMU 10.0.13 TCG，分别用 q35/ICH9 与 pc/i440FX。SeaBIOS 1.16.3、OVMF 2025.02。无 KVM、VMware 或实机验证，未使用 Codespaces 或触发日常 CI、发版、打标签。

| 验证场景 | 实际结果 |
| --- | --- |
| SeaBIOS q35 和 pc | `reboot` 通过 8042，QMP 收到 guest-reset，再次显示 Shell；`shutdown` 通过 ACPI S5，QMP 收到 guest-shutdown，QEMU 正常退出 0 |
| OVMF q35 和 pc | 记录到 UEFI RuntimeServices ResetSystem Cold 和 Shutdown，分别观测实际复位、重新进入 Shell 和退出 0；未使用 ACPI 回退 |
| SeaBIOS pc 禁用 ACPI | 无安全关机入口时提示不支持，仍能通过 8042 重启 |
| 旧版本对照 | SeaBIOS pc 上两个命令均提示不支持。新版守卫不再依赖 QEMU CPUID 或 q35 机型 |
| 构建与回归 | `make -j4 all check iso live-usb`、`make smoke` 双固件通过；39 项宿主固件表正常与负向测试 |

QMP 只读取事件和截图，不用 QMP 指令替代系统重启关机。PNG 是实际 QMP 显存图；关机成功用 QMP 事件与进程退出状态验证，不能用黑屏截图代替。并发 OVMF 首轮等待串口超时（日志保留），同一树逐个、延长等待后均通过。首次 LeakSanitizer 不支持容器 ptrace，关闭泄漏检测后 ASan+UBSan 宿主用例通过。

复跑：在此提交下运行 `make -j4 all check iso live-usb`、`make smoke`，安装 QEMU、OVMF、Pillow。依次运行而非并跑：

```sh
TOOLS="$(make -s tools-dir)"
T=/path/to/archive/test_power_final.py
python3 "$T" --build build --tools "$TOOLS" --out /tmp/test-legacy --firmware bios --machine pc
python3 "$T" --build build --tools "$TOOLS" --out /tmp/test-uefi --firmware uefi --machine q35
python3 "$T" --build build --tools "$TOOLS" --out /tmp/test-no-acpi --firmware bios --machine pc --no-acpi
```

支持范围：已验证的 UEFI 运行时映射、8042 复位、可核验的传统 ACPI I/O PM1/S5；不宣称完整 AML 解释器、硬件精简 ACPI 或任意真机兼容。更多用例、边界和独立运行记录见 `driver-runs.md`。
