# S3-SDK / S3-RUNTIME-1：独立 freestanding 字节库

产品提交 45dde12d08b4019fe032d24c955ab65c803190e9，源树 a30cf049866100632fca3d16caddb3fd54bddbb7，父 340d111db3fd557df05091ca62a5fb16d2319699。x86-64 宿主持久机、QEMU 10.0.13 TCG，无 KVM/真机或远程 CI；日期和固定工具版本见 build/tools.log。

显式 make sdk 只产生 x86-64 ELF/SysV C 调用约定的确定性静态归档与头文件。四个版本化函数是无依赖的非重叠字节复制、字节填充、精确 -1/0/+1 的无符号比较和有界 NUL 长度。提供合法调用前置；零长度不访问指针。不是 libc、CRT、sysroot、安装包或系统 ABI；没有分配、I/O 或系统调用。未放入默认构建、早期样本、内核、ISO 或 USB；没有提供 MeridianOS 运行或加载入口。真正的应用运行时仍待完成。

## 复现

1. 对同一源树在两个不同目录执行 make -j3 BUILD=build/det-a sdk 与 make -j3 BUILD=build/det-b sdk。专用目标只需 GNU Make、Clang 和 GNU ar，无需 NASM、Rust、LLD 或缓存下载。运行 bash tools/structure.sh EVIDENCE FIRST_BUILD SECOND_BUILD。比较字节完全相同的头、GNU ar 成员和 x86-64 ELF ET_REL 对象，核对精确导出符号、无未定义引用、可执行入口/程序头、动态/TLS 节或 syscall/软件中断指令。
2. 运行 bash tools/host.sh EVIDENCE SECOND_BUILD/sdk。C 宿主 ASan/UBSan harness 运行 16,000 组 oracle 数据与 258 个保护页位置、零长度/NULL、重叠只读比较、边界无越界读写；C++17 与 Rust extern C 宿主程序静态消费同一个归档。再分别做 C/C++ 无系统头或运行时、Rust no_std 加现有宿主 SYSV core 的 ELF 可重定位合并验证，所有合并对象无未定义符号，不做 MeridianOS 可执行文件且不进 guest。
3. 用同提交另一干净检出，按 make tools-dir 指定目录注入已固定且由 Make 复查哈希的缓存。执行 make -j3 --jobserver-style=pipe BUILD=build/stock all check，再依次跑 make BUILD=build/stock smoke-uefi 与 make BUILD=build/stock smoke-bios。tools/screens.py 把 pinned smoke 实际 QMP PPM 无损重存为 PNG。此处 stock 仅回归原系统，仍运行旧的隔离 Virtio 写入并恢复子测试，不宣称这次运行以 SDK 为目标或测试了 USB 实际启动。
4. 执行 make BUILD=build/stock iso、xorriso -indev build/stock/MeridianOS-x86_64.iso -find / -exec lsdl。确认无 SDK 输出树、正常内核 map 和 Live PE 检查无新符号、展开 ISO/USB 依赖无 SDK；已生成的 NASM 样本与前测未变。USB 仅作静态构建图检查，未启动。用 CONTENTS.sha256 与 python3 -B tools/audit.py 复核文件归档。

首轮宿主链接与固件均通过。保留开发前检的两条失败：roadmap 原始 Markdown 写入若干字面转义换行（未做成最终源码），介质隔离前检错误地假定 Live 会产生 map（原版只有 PDB）；终版明确检查 Live PE、完整 ISO 命令图、原版内核 map 与 ISO 清单。
