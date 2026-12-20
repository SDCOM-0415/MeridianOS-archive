# 阶段 2 构建工具迁移复验

- 主仓提交：[beb28b4](https://github.com/SDCOM-0415/MeridianOS/commit/beb28b42136564814383c9b8419bde4d28b0bdce)；本地验证树 `87dbc223878676679ff9b948f5058cf1cd9f9fda` 与主仓一致。
- 工具标签 `meridian-tools-v1`，存档仓提交 `a979aa355155fd11f2602247d54f63c8479ee4e2`。主仓没有 `scripts/` 或 `tests/`；从干净检出和空构建目录匿名下载固定工具。
- `make -j4 all check` 通过（5 个宿主测试程序、16 项 Python）；`make smoke` 通过 UEFI / OVMF 1280×800 与 Legacy BIOS / SeaBIOS 1024×768。QEMU 10.0.13，q35 / TCG。
- 启动、重启、虚拟终端切换和状态恢复、线程回收及测试盘往返均通过。常规 smoke 末尾的 #UD 与 PANIC 为主动触发，验证独立诊断通道。未实测 KVM 或真机。
- `logs/build-smoke.log` 是本地验证命令输出（临时主机目录已整理）；两套 COM1/COM2 原样保留。QEMU 截图以 Git LFS 保存。
