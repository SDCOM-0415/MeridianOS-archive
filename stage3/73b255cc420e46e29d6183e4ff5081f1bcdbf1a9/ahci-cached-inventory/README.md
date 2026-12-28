# S3-DEV：AHCI 已退役端口的磁盘清单

- 日期：2026-12-28（UTC+8）；主仓 `73b255cc420e46e29d6183e4ff5081f1bcdbf1a9`；基线 `4b1ce4e44042e1c19307402fe811ee6abe7c0b2a`，发布树 `36a5e0891039dcbfba5f5ac5d6c08d89a583cf3f`。
- 环境：隔离 x86-64 Linux 容器，Clang/LLVM 19.1.7、GCC 14.2.0、Rust 1.85.1；QEMU 10 仅 TCG。

## 宿主状态对照

在仓根 `python3 -B /证据目录/make-fixture.py > /临时目录/fixture.c`。用 GCC（`-O2 -fsanitize=undefined -fno-sanitize-recover=all`）或 Clang（`-O2`），加 `-std=c17 -Wall -Wextra -Werror -DOS_AHCI=$a -DOS_SHELL_INSTALLER=1 -Iinclude`（a=0,1），编译生成的 C 后执行。四档通过。调用生产缓存查询、公开列表和安装列表；测试数组、资格读取回执仅在宿主内存。不接驱动或介质。覆盖整组失效、其他控制器和 Virtio、只读状态、上限、身份、资格读取期间的同组失效；较早的已检查行在返回前被降级，较晚的失效行不会检查。不修改盘表、当前卷、DMA、安装授权或写盘条件。

初轮手工更改整数类型时留下多余逗号表达式，Clang 拒绝；修正后重建。首次宿主同时要求 Clang UBSan，当前工具链缺该运行库；改用上述矩阵。AHCI=0 的宿主行为与旧档一致，但同参数反汇编对照**并非逐字节相同**（包括局部载入和寄存器分配），不把它写成对象不变。只验证源码正常状态和空盘来宾，不复现驱动故障。

## 默认镜像与双固件冷启

`make -j3 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso` 通过：5 个 C 与 23 个 Python 宿主测试。Live PE 为 1,019,392 B，低于 1,031,680 B 硬上限 12,288 B；ISO 20,260,864 B，SHA256 `1601cf8ed44a184ed44229b51862c470ae91efdfbf065b0003793f593a56e3be`。

根代理在 19:47–19:50 独占窗口内 `python3 -B run-live.py SOURCE RUNTIME ISO_SHA TREE`，QMP 验证 TCG、无网络，只准只读 Live ISO 和所需固件（UEFI 用独立变量副本）。无数据盘。首轮误选默认未开启的可选 `disk info 1`，两固件均返回 Unknown command，归为用例设置失败。窗口内换回默认 `disk` 重跑：Legacy BIOS 与 OVMF 均冷启动、报告无磁盘和 RAMFS、正常退出。两份 PNG 为重跑从来宾实际捕获的画面。未在来宾注入 AHCI 停机或实测真实盘，未验收运行期 HOME，不勾路线图。只保留关键段和完整日志哈希，不提交镜像、原日志或测试打包。
