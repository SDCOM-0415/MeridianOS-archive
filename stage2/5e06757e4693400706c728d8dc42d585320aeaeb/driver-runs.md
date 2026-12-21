# 电源驱动独立验证记录

2026-12-21，x86-64 Linux 云容器，QEMU 10.0.13、TCG、256 MiB、1 vCPU，双启动只读 ISO，不接物理磁盘。未运行 VMware、真机或 KVM。串口 1 输入，串口 2 观察固件分支，QMP 只作事件采集与截图，不注入复位或关机。

- 基线 a12da4b731d591e3ba264f45136bb8f3ad3b1733：i440FX/SeaBIOS 首次 QMP 启动超时，串口尚未创建（baseline-pc.log）；延长 QMP 启动等候再跑，两个命令均返回不支持（baseline-pc-retry）。
- fd57c1684d22975b97a6daf53c854464931bc5fd：执行 make -j4 all iso，Legacy q35、pc 都能通过 8042 复位、再次进入 TTY 后 ACPI S5 关闭，见 initial-build.log 和 legacy-*。
- 5d3439e0207d2843b5f4d4ca317d86d1000d826f：执行 make -j4 all iso，OVMF q35、pc 均经 ResetSystem cold、ResetSystem shutdown 完成，见 efi-build.log 和 efi-*；pc/SeaBIOS acpi=off 关机显示不支持，8042 仍可重新启动，见 no-acpi。
- a9304d04abc381cc75145a3775912a5f5cdd4fe2 与主仓整合 df1e649ae7b4128930aa58277df84825128c9aae 树相同 5e99c2ad2b9e3fefae1143822d6d4f8572e9bf7e。make -j4 all iso check、make BUILD=/tmp/power-min SHELL_TOOLS=0 -j3 all 通过，见 final-build.log、minimal-build.log。pc/SeaBIOS 通过，见 final-bios；并发运行时 q35/OVMF 在 60 秒内无首屏串口输出，final-efi.log 如实记录该次超时，重跑以整合版结果为准。宿主 ASan/UBSan 固件解析 39 项通过，见 host.log；首次启用 LSan 时 ptrace 环境不兼容，见 host-lsan.log。该宿主测试不执行任何端口 I/O 或固件函数。
- 主仓验收以主仓最终 SHA 对应目录的整合测试为准。每次命令及 QMP 返回见各同名 .log，截图含 guest 首次按下回车前的 reboot、重启后 version 和关机前的 shutdown 输入，来宾实际结果以 QMP guest-reset → 第二次引导提示 → guest-shutdown、退出码 0 为依据。

从主仓目录运行，ARCHIVE_TESTS 指向本记录测试文件所在位置；固件文件路径由环境提供。先 make all iso，工具按主仓的完整 SHA 校验。

```sh
cc -std=c17 -Wall -Wextra -Werror -g -ffunction-sections -fdata-sections -Wl,--gc-sections -fsanitize=address,undefined -no-pie -DOS_SHELL_TOOLS=1 -Iinclude -Isrc/boot "$ARCHIVE_TESTS/test_firmware_power.c" src/arch/x86_64/acpi_power.c -o /tmp/power_fixture
ASAN_OPTIONS=detect_leaks=0 /tmp/power_fixture
for fw in bios uefi; do
    for m in q35 pc; do
        python3 -B "$ARCHIVE_TESTS/test_power.py" --build build --tools build/meridian-tools/* --out "$RESULTS/$fw-$m" --firmware "$fw" --machine "$m"
    done
done
python3 -B "$ARCHIVE_TESTS/test_power.py" --build build --tools build/meridian-tools/* --out "$RESULTS/no-acpi" --firmware bios --machine pc --no-acpi
```

复现旧版使用 --firmware bios --machine pc --expect-unavailable。支持 ACPI 传统 PM1a/PM1b SystemIO 与常量形式 _S5_ 包，非完整 AML 解释器；EFI 仅对已验证有效的运行时表及可映射地址范围调用服务。
