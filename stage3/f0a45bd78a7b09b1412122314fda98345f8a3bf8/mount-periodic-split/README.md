# 挂载服务周期读超时分段

- 日期：2026-12-28（UTC+8）。
- 主仓：`f0a45bd78a7b09b1412122314fda98345f8a3bf8`；基线 `b6683e20db3e981727e7d7ba62411a58ab1feb8a`；测试树 `0c521ade3f3f19ffb7c4d9ce3d0432c90ce7dfc1`。
- 环境：隔离 Linux 容器，宿主 Rust 对照、Clang/Rust 静态 PE 链接。未运行 QEMU。

## 命令与结果

在主仓根，令 `source` 为存档测试文件路径，`out` 为仓外路径。分别不加/加 `--cfg os_installed_mount_periodic_trace`，对 O0/O2/Oz 执行 `MRD_SRC="$PWD" rustc --edition=2021 -Dwarnings -Copt-level="$opt" -Coverflow-checks=yes "$source" -o "$out"`，运行 `"$out"`。六档通过：首读原格式、周期入队前、停泊后同拍、先交其他任务、缺失、逆序、重复选取、正常或其他状态后清空、采样返回后超时。首轮测试夹具没有在关闭分支调用原 `another`，被 `-Dwarnings` 拒绝；补齐测试覆盖后六档通过，不修改被测模块。

静态构建命令：`make -j3 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 EARLY_ELF=1 EARLY_RUN=0 EXT4_PROBE=1 SHELL_LOCALE=1 INSTALLED_AUTHORITY=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_MOUNT_PERIODIC_TRACE="$mode" installed-root-programs installed-root-base`，其中 Rust 工具链已具备项目规定的目标，候选取 mode=0、1，基准取 mode=0。三档均通过。用 `cmp` 对照 mode=0 的 `build/installed-root/kernel.base`，逐字节一致。三档模板的 .mrdroot 均全零，绝非实际可授予权限的镜像；新行字符串仅在 mode=1 出现。

## 判读限制

旧双固件 `later 52` 属于另一棵未合入测试树上的周期读、第一次 pending 复核到期，采样未开始。另一旧 Legacy 记录是在首读的第二次 pending 到期，采样已返回。不能用其中一条代替另一条，也不能归因为磁盘慢或调度错误。新分段只在原观测档使用实际停泊时钟、同一 FIFO 票的控制台交接和首次复核时钟。缺乏有效交接和越序均明确标出，未增加时钟、读盘、期限或重试。当前未在来宾重新复现历史失败，未断定原因或修复，不勾路线图。无来宾截图。
