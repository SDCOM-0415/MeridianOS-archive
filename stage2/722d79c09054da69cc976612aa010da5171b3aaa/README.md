# 阶段 2 GitHub 存档切换复验

- 主仓 [722d79c](https://github.com/SDCOM-0415/MeridianOS/commit/722d79c09054da69cc976612aa010da5171b3aaa)，测试树 `7c6f3ae4247a3011e7c3980eb091c9d162ab6eb0`。
- 真正干净的构建目录；Make 禁用 Git，从 GitHub raw 按重写后的快照 `1e0f8af18dbf9bf11da62aa5f7c1f7ce18d38eda` 读取 11 个文件并逐一校验，离线缓存复用通过。
- `make -j4 all check` 通过（5 个宿主测试程序、16 项 Python 测试）；`make smoke` 双启动通过：UEFI/OVMF 1280×800、Legacy BIOS/SeaBIOS 1024×768。QEMU 10.0.13，q35 / TCG。未验收 KVM 或真机。
- 冷启动及复位、双 TTY、调度及受控测试盘往返验证通过。最后的 #UD 为 smoke 主动触发，用于验证独立诊断通道。
- 本地构建/测试命令输出在 `logs/build-smoke.log`（已整理临时路径）；两条启动链的 COM1/COM2 日志原样保留。截图和镜像是普通 Git 对象。
