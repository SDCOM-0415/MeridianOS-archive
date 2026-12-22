# 阶段 3A-1：恢复开发前的双链基线复核
- 日期：2026-12-22 UTC。主仓：`5162859add3f6c059d36a010b1253c51ae2a67f6`；构建工具：`f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。
- 环境：干净检出的 Debian 13 x86-64 容器，Clang/LLD 19.1.7、NASM 2.16.03、Rust 1.85.1（含 x86_64-unknown-uefi），QEMU 10.0.13 q35 / TCG（无 /dev/kvm），OVMF 4M 和 SeaBIOS 1.16.3。
- 使用固定 Rust 版本：`make --jobserver-style=pipe -j4 BUILD=build-pinned all check iso`；随后 `collect-smoke.sh <证据目录> build-pinned` 逐一运行 `make BUILD=build-pinned smoke-uefi` 和 `smoke-bios`。全部通过。宿主 C/C++ 测试与 23 个 Python 测试通过，ISO 构建报告有两个 El Torito 引导项。
- 初次复核并行启动未安装的 Rust 版本发生下载竞争；用 Rust stable (1.100.1) 临时做环境检查时，ISO 一度缺少 mkfs.vfat。分别修复工具链安装、补齐 dosfstools/mtools 后，stable 构建与双固件 smoke 通过；随后按上面命令以固定版本在独立目录重新构建和测试。
- 日志包包括失败尝试与通过结果，容器私有路径已替换为占位符。两张 PNG 是 QEMU 实际截图。没有复测 ISO 冷启动、真机、KVM 或后续 3A 增量；不改变现有里程碑验收状态。
