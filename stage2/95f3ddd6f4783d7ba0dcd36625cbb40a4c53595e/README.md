# GNU 风格 rm 与完整构建回归

2026-12-22，GitHub Actions [运行 51095025660](https://github.com/KSL-SERVER/MeridianOS/actions/runs/51095025660) 第 1 次执行，15:24 UTC，结论为通过。

- 主仓 [KSL-SERVER/MeridianOS@95f3ddd6f4783d7ba0dcd36625cbb40a4c53595e](https://github.com/KSL-SERVER/MeridianOS/commit/95f3ddd6f4783d7ba0dcd36625cbb40a4c53595e)，main 干净检出，默认模块配置。
- 工具标签 `tools-20261222-gnu-rm`，下载固定到提交 [f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da](https://github.com/SDCOM-0415/MeridianOS-archive/commit/f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da)，11 个文件均通过 SHA-256 校验。变更的 [tests/shell.c](https://github.com/SDCOM-0415/MeridianOS-archive/blob/f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da/tests/shell.c#L157) 摘要为 `edc47e0f2d1c0c80f05bd3b6fb41bb3a9728227bdc8e06e5921798c1ab6c7cfb`。
- GitHub 托管 Ubuntu 24.04 x86-64，Clang/LLD 18、Rust 1.85.1、NASM 2.16.01、QEMU 8.2.2，OVMF 与 SeaBIOS。两条启动链均由 QMP 确认使用 TCG。

## 原因与结果

[滚屏修复前后的旧日志](../11fa9eaa01a3a02b2cdda23a69d2ec4a7d335a40/README.md) 均在旧工具版本 `0d06084` 的 Shell 用例第 158 行失败。此前断言要求 `rm -f /NO*` 输出未匹配警告。此次更新主仓的工具版本，保留内核实现。

| 范围 | 结果 |
| --- | --- |
| 完整构建与宿主程序 | 通过。生成 EFI、Legacy BIOS 与受控 virtio 镜像。surface、boot-map、tty、console、shell 五个宿主程序和 23 项 Python 测试全部通过 |
| RAMFS Shell | 通过。无匹配时 `-f` 仅有回显和提示符，拒绝删除 `..`，保护根目录后仍能读回原文，展开根目录下各项后无需旧菜单，`-i` 接受确认后删除文件 |
| UEFI | 通过。GOP 1280×800，[画面](qemu-screen.png)、[串口](qemu-serial.log)、[内核](qemu-kernel.log)、[加速](qemu-launch.log)、[QMP](qemu-qmp.log) |
| Legacy BIOS | 通过。VBE 1024×768，[画面](qemu-bios-screen.png)、[串口](qemu-bios-serial.log)、[内核](qemu-bios-kernel.log)、[加速](qemu-bios-launch.log)、[QMP](qemu-bios-qmp.log) |

普通 smoke 使用受控 virtio 磁盘副本，覆盖冷启动、复位、虚拟控制台切换与恢复等。末尾的 #UD 和 panic 来自脚本主动执行的 `fault` 命令。上述 rm 断言由宿主 Shell 用例执行。本次未单独覆盖 FAT32 删除、全部递归交互组合、压力或真机，不据此关闭 S2-RM。

## 命令与产物

```sh
make tools
make -j2 CLANG=clang-18 CLANGXX=clang++-18 LLD_LINK=lld-link-18 all check
make CLANG=clang-18 CLANGXX=clang++-18 LLD_LINK=lld-link-18 smoke
```

[构建、单测和双链启动日志](build-check-smoke.log) 摘取本次作业从 make tools 至 BIOS 通过的区间，去掉终端颜色控制码。两张 PNG 由原始 PPM 无损转码并逐像素核对。原始 [Actions 产物](https://github.com/KSL-SERVER/MeridianOS/actions/runs/51095025660/artifacts/17562117365) 的 ZIP 摘要已核对。

```text
ec02768db21d61161df82f50d5932dd04038c76a1539f81aa5c139b75ff13287  meridian-os-x86_64-dual-boot.zip
93703397b175eaf1acfc65fe23700ac4fbfb52a879ef8bd44856b1b992b2278f  esp/EFI/BOOT/BOOTX64.EFI
b00e40906eaaa0194a4c32c19efbc5596765f035e0c57c76c58ef9ce2d75a205  meridian-bios.img
df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597  virtio-test.img
```
