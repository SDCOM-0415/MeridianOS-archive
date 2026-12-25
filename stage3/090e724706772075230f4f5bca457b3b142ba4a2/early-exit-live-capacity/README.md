# S3-PROC 构建子项：内置退出观察的 BIOS Live 容量

本记录是集成前的独立源码验证，不能替代最终主仓提交的复测。基线 `578ea4973f620b15060897bf89793b70e5d8d4c7`。本地候选 `ec58bbed41aed6c004c37b782e9003e24145f25e`，树 `97b68c2016b061a9f1fe15e6a504282256041813`，补丁摘要 `4ed4e18cb197d38488cbfdb2438fdb768e06701265d2d80d100638b01be18bd5`。本批只改 Makefile，尚未包含一次性收取接口。

2026-12-25 UTC；x86-64 Linux 云容器，UID/GID 1000:1000，umask 0077，LC_ALL=C，TZ=UTC。Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2.0、GNU Make 4.4.1、NASM 2.16.03、xorriso 1.5.6、mtools 4.0.48、mkfs.fat 4.2、Python 3.13.5。每个配置使用干净检出，预置固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，由 Makefile 逐文件校验 SHA-256。未运行客机、真机或使用物理磁盘；无运行截图。`$archive` 指与下列摘要对应的本地夹具目录（不随本记录保存）。

命令：`nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [开关] all check iso usb`。默认不加开关；紧凑对照为 `RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1`；观察开/关为 `EARLY_RUN=1 IPC_ENDPOINTS=1` / `EARLY_RUN=1 IPC_ENDPOINTS=0`，开也是 `EARLY_RUN=1` 的默认 IPC 选择。各次 check 均执行 surface、boot-map、TTY、console、Shell 五个宿主程序及 23 项 Python 测试。日志中的固件/加速选项是脚本单测，不能作为实际启动记录。

## 构建与失败记录

沿用存档 [既有观察开/关组合](https://github.com/SDCOM-0415/MeridianOS-archive/blob/1ec57bdbf742d2a9a8b9378e3c06217c1e37008c/stage3/a97da8aa4e324f826a6d3e074e9f8ab80d303769/proc-ipc/README.md)。原树已能编译、链接并通过宿主 check，但 Live 介质布局退出 2，`bios_image.py: error: PE exceeds the BIOS payload limit (1031680 bytes)`，该次未生成 ISO 或 USB。只在明确的 EARLY_RUN 构建把既有 IPC 对象体积优化扩展过来，保留原本的服务重试与时钟诊断双开条件。IPC 原生功能、开关默认值、CPU 边界、引导容量不变，未裁剪安装器或默认功能。

|配置|结果|普通 PE (B)|Live PE (B)|余量 (B)|原始日志 SHA-256|
|:--|:--|--:|--:|--:|:--|
|578ea497 观察开|失败：Live PE 超限|484,352|1,034,240|-2,560|`eb3c7113beb6a62f84750ef8f45f638226acb473a589e99a44521ebe8cb3e835`|
|578ea497 观察关|通过|475,136|1,015,296|16,384|`f674ec3e9448900590570b67d0a1bbd02a9c871dbd345e63da54639cb5092ba0`|
|578ea497 紧凑|通过|483,328|1,031,680|0|`4fedb77112dfc0613c902c0a2675a9ee96048a1af7be7c7e41711116f8e60239`|
|578ea497 默认|通过|477,184|1,019,904|11,776|`7299e80b0219530d20e5a6d4f6e5a022142531a0c67ac91c71c640680d4f045f`|
|容量补丁观察开|通过|481,280|1,027,584|4,096|`14e8833f64b54ea2c5a07b2810a0ae46ed0fbb88e23b96a16f227b152edc3568`|
|容量补丁观察关|通过|475,136|1,015,296|16,384|`b974f8168d2c2bed05c84e512ef3d34487b78217d418d921a6d2d5fc27eaa2e3`|
|容量补丁默认|通过|477,184|1,019,904|11,776|`0d66b96d757a9cca37d371fd30a9f9180f48c9697b67bdc2d8aeb41e70de9a45`|
|容量补丁紧凑|通过|483,328|1,031,680|0|`7c396a6dde2f9b07000e1a2d6bd1ccacc7a48bd36f9dcdef1240d8c96abc056c`|

原树与容量补丁在关闭观察、默认和紧凑三种对照下，普通 PE、Live PE、ISO、USB 四份工件的 SHA-256 逐一相同。开启 IPC 时，Live PE 同时包含自身和内置安装 PE，原树 1,034,240 B，优化后 1,027,584 B，余 4,096 B。

先前在 `91d2d0aa48b425426f7a978119df0b9b92e01ce2` 原树和仅增加监督者收取的本地候选 `6697a868dd5e95b8e49924f677ad0dba4e5d69cf` 也复现同一上限错误，均为 1,034,240 B。两份失败日志 SHA-256 依次为 `c57b99ac893d705eb28a366b4927f8e4fddd5a438ea76b6dec6fec033136c1d9`、`8a36bd476c8b7492b39ffbfcd89ab249b214b4c7e61590b0c4eb4b4a2ac52233`。独立编译候选 `ipc.rs`（UEFI 目标、事件与发现开启），`llvm-size` 显示 text 从 7,261 B 降到 4,210 B（opt-level 2 → s），目标对象对照日志 SHA-256 `9506bc8b57cb94fe1d143f11e5e8f5a4786592d29f71d0294859bdc15c4053e8`。未改 Rust 账本或架构层的优化级别。

## 宿主对照

主仓根目录运行 `nice -n19 bash "$archive/tests/early-ipc-size/check.sh" "$(mktemp -d)"`。8 组 make -nB 规则核对：IPC 仅在早期观察开启或原两项同开时附加一次 -C opt-level=s；服务计划原条件不变。实际 IPC Rust 源码分别按 2 和 s 编译，保留 os_ipc_events 及 os_ipc_discovery；C 夹具带 ASan/UBSan，关闭泄漏检测，Rust 未插桩。使用模拟单核保护，无事件订阅，若意外进入事件回调即失败。两次输出完全相同：`IPC parity OK: rounds=256 sent=2816 received=2816 checks=207872`。覆盖服务登记与退役、授权拒绝、空满队列、环绕、发送方退役后保序排空、尾部清零。日志 SHA-256 `609fef6200a0160f628a693d44b5fee34ea4ea430382cf66cdc132a8f0f62551`。同目录 `switch.sh` 以同样参数重用一个构建目录，独立编译 IPC 目标，EARLY_RUN 0→1→0 三次均触发重编，首尾对象 SHA-256 相同且不同于中间对象。日志 SHA-256 `cec936b89585c22982f6ad7961b34f7806f07b6f7f8e47d55dd802aeefa1d7f2`。未验证真实中断、调度、事件通知或双固件启动，不勾选阶段验收项。

- `check.sh`：`c0c588c7df4b47f7b0a4d80798586e71b8853b2e74e0f1603d2afde5524cadc8`
- `compact-ipc.c`：`00e6cf2bd91026c9c4cb57d038c9f623647d654735bb76d92ef209ca1a96d4a8`
- `no-watch.c`：`b329d0fd96bae5cc30be60aa1a39db15ff07c33736fc8f4e933047fa2e077f66`
- `switch.sh`：`bf59116428627b8544e25535d130e0114e92678f1d53da7edc7909e65cd742c4`

## 已推主仓整合树复验

主仓 `090e724706772075230f4f5bca457b3b142ba4a2`，树 `ab2d1ed3c24d9e12e7389a16c9645763d943236d`，父提交 `c9e0a0de62f522ec37877a5468a8db49976e0755`。上述四组 clean 构建均通过，Live PE 依次为观察开 1,027,584 B、观察关 1,015,296 B、默认 1,019,904 B、紧凑 1,031,680 B。硬上限不变。最终夹具首轮因未加载固定工具 PATH（`rustc: command not found`），未执行断言；加载与构建相同的固定工具后通过，末行 `HOST_IPC_COMPACT_PASS`，两优化等级各 207,872 项一致。未跑客机、无截图；没有普通用户进程验收。

```text
ee08cb0c356b2b8dc24dbdd2da59bef47c74b37752cd95ad66734340c932dfe3  capacity-on.log
9e55ef9044b768562b5f294a232ce0f3d0c74ca4e6835801d22ff7cf20d35260  capacity-off.log
8a440fcd2e06887b4b7a83c2145e038762657afed5336c112d515dba333f14e3  capacity-stock.log
50807a0d343d5a7bb073a80143b17c3fd6bec4ac6b98f87fc9c299392c073f70  capacity-tight.log
4b8368ca6cafb47f9be61668921b1b13c925caf83703456e470a6b6fc4e672b7  host-capacity.log
daee8531de8a3823e1a7e0d00cb1a053c5cc3ec32c9518bc2f31519757e32abb  host-capacity-retry.log
```
