# 部署正常停机前退役专用输入与显示

2026-12-28（UTC+8）；主仓 `4a9352d1b25eda7367797e2b2f4569b5185799e3`，基准 `73b255cc420e46e29d6183e4ff5081f1bcdbf1a9`，发布树 `5851dca7d5aeb4b0debdb81b5ad688aaf71b7b56`。隔离 x86-64 Linux 宿主容器；无 QEMU、真实 PS/2、VGA 或普通会话。

在源码根运行 `bash /证据目录/host.sh`。真实退役与包装函数从该树提取，硬件归属、I/O 和画面函数使用仅计数的惰性夹具。GCC/Clang × O0/O2 各 23 个用例：未接手、失败已失效、非主管或不可保护时无硬件访问；已隔离仅终止原登记，不再重绘；武装状态按原 IRQ 与扫描面独立证明，确认仍属己时才执行原清理；证明缺失或设备未成功停扫时仍不可复用；重复退役不重复访问。没有建立任何凭据、所有权或授权。

按 `-std=c11 -ffreestanding -Wall -Wextra -Werror -DOS_EXT4_PROBE=1 -DOS_INSTALLED_FIRST=1 -DOS_INSTALLED_AUTHORITY=1 -DOS_PROTECTED_CONSOLE=1`，加 `-Iinclude -Ibuild/generated`（生成文件用既有构建），分别用 GCC 和 `clang --target=x86_64-pc-win32-coff` 在 `-DOS_INSTALLED_PS2=0/1 -Os -c` 编译 `src/boot/installed/main.c`。两目标的专用驱动另以同样选项、PS2=1 和 69 个点组成的**无效** `OS_PS2_TARGET` 编译对象；不经过 Makefile 的已批准目标，未链接、部署或启动该板型。关闭档用 GCC `-E -P` 对照前后，完整预处理输出逐字节一致，符号仍直接调用旧 `os_arch_halt`；开启档仅在正常终态两处新增调用，启动过服务的分支先按原流程排空。未改变 panic 或维护/Live 源码。

保留原串口诊断；任何屏显清理仍受原归属限制。真实终端、凭据来源与普通登录未验收。不勾路线图。无图形步骤，不附截图。
