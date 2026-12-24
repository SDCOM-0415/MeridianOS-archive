# 3A-4 · 只读 RAMFS 样例初始化易失目录

2026-12-24 UTC，x86-64 Linux 云容器。被测源 `f20c6fdd1884860e94ba1c300ac89397d6e9782d`，树 `700147ea8b24599f5622bd284151948f259bf00d`，基线 `725c1861daccab3ec3c3db975dff66e5b26729c6`。仅可信内核服务显式取指定标识、修订号的 RAMFS 样例供空表使用。无登录、授权、持久化、自动导入、用户态或里程碑完成声明。

## 构建与宿主

- LLVM 19.1.7、Rust 1.85.1、NASM 2.16.03、GCC 14.2.0。固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 经 `make -j1 tools` 核验。干净目录分别运行 `nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`，基线与新默认各一次，附 `ACCOUNT_SEED=1` 两次。四次均通过项目宿主测试及每轮 23 项 Python 检查；启用版两次的 EFI、BIOS、Live、ISO、USB 五件逐字相同。
- 安装 PE 477,184 B；各次 Live **1,019,904 B**，上限 1,031,680 B，余 11,776 B。两种默认 PE 的代码段与基线相同，整文件因只读数据变化而不同。启用后仅账户单元用 Rust 尺寸优化；两个 seed 符号只在启用配置出现。拒绝非法开关和缺 ACCOUNT_DIRECTORY 或 SHELL_RAMFS；同目录 0→1→0→1 的符号检查通过。
- 仓外纯合成夹具：`nice -n19 bash host/objects.sh`，`nice -n19 bash host/check.sh`，`nice -n19 bash host/prefix.sh`。实际 Rust 注册表、目录、RAMFS，生产 C 取快照桥，测试 VFS 前缀与故障注入。C 调用端与导入适配器开启 ASan/UBSan，Rust 对象未插桩。旧 32 B 调用者可用新旧表的 head/replace/lookup；短 VFS 和空回调均拒绝。启动前已有样例也不自动导入。O2/s 非服务上下文拒绝且不读文件，显式成功只读一次，1,048 B 快照（含文件标识和修订号）不变。
- 最短可用 VFS 与完整 VFS 各 8,363 次导入尝试；各含 8,192 组确定性样例，3,072 次成功、5,120 次拒绝。覆盖 8+8 行、747 B 最长合法样例、1,024 B 非法输入、23/24 字节名称、数字溢出、前向引用、截断、缺结束行、尾部错误、过时标记、获取失败、模拟释放失败、代次竞争、非空拒绝、重启与旧代次。按声明长度检查整个样例，不凭前缀发布。

## 首轮失败与复核

1. 裸目标首次 `llvm-nm -u` 检查发现尺寸优化引入 memcmp 与 copy_from_slice 失败分支。改用有界字节迭代后复核 Rust O2/s、C O2/Oz，均只有已有依赖。不将首轮记作链接通过。
2. 初跑 LeakSanitizer 因容器限制中止。保留 ASan/UBSan，以 `detect_leaks=0` 重跑 `./legacy old` 及 `./installed` 的 short、null、minimum、full 四个模式均通过，未验证泄漏检测。另有辅助 Git 检查参数错误，后用提交、树及补丁校验，不声称全历史核验。
3. 私有测试副本通过 `make -f Makefile -f ../guest/probe.mk -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 ACCOUNT_SEED=1 iso` 只注入测试调用者。首次整对象 cmp 失败，脚本末行误报成功。复核账户 Rust 对象完全相同；两份 C 对象仅 COFF 时间戳有异（偏移 4、5），其余逐字一致。夹具不是产品。

## 独立源的四次 QEMU 验证

2026-12-24 11:45:59–11:47:45 UTC。私有 `python3 -B guest/window.py run`，共享独占锁。QEMU 10.0.13、Q35 单 CPU TCG、256 MiB；只读 IDE CD、无网、无 HDD。SeaBIOS 与 OVMF（只读 CODE，独立临时 VARS）各跑产品和夹具。运行前后核对四份 ISO、源码、工具与固件摘要；退出 QEMU=0。未测连接硬盘时的写入或真实设备。

- 产品两路：`ls` 为 `(empty)`，无测试入口。ISO SHA256 `cdde37321dd086b534104e8aced791a677a078ce390a1d8bcb8afd1868f83d4f`。
- 独立内存样例两路：`PROFILE FIXTURE PASS: prefix/stale/seed/lookup/replay/source-unchanged`。拒绝不完整记录和过期修订，显式导入后可查两行，拒绝重复提交，回读样例与原文相同。ISO SHA256 `a419cd00b9016664837d74fb71acecc3271fdd4673108cda380e86f56778e66e`。产品不含夹具。
- 四路均正常回到 TTY；无盘时可选 FAT32 模块报告 `id=6 status=-7` 后使用 RAMFS。PS/2 的 pwd 和串口 version、ls、whoami、hostname 通过；身份显示仍为 kernel-shell。逐张复核 QMP 原生 PNG：BIOS 1024×768，UEFI 1280×800。图仅本地，不重复归档。

整合静态复核：`3ad44c41dbea4318af9f66f26ece935c850b3971` 相对 `5b50f3c4d9b953774e11df74a0d67f9386fd459e` 的 8 文件增删行与被测补丁完全一致，旧 VFS 定版读取前缀不变。另启 RAMFS_TIMES 时，成功捕获会记内存访问时间，即使随后文本被拒绝；这不改变文件字节、标识或修订号。四次 QEMU 验证针对独立源，不覆盖整合版本或两选项同时启用的配置。
