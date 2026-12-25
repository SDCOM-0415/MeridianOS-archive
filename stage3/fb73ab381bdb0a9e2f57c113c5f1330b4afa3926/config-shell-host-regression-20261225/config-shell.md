# S3-CONFIG：现有维护终端配置路径复核（仅宿主）

2026-12-25 UTC。主仓 `fb73ab381bdb0a9e2f57c113c5f1330b4afa3926`，源树 `d434a710dafaa80b4a6da853124c8cea382a280c`。Linux x86-64 独立容器，GCC 14.2.0、rustc 1.85.1；固定开发工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。不改产品、不运行虚拟机、不访问实际 DATA 或设置盘。

- C17 `gcc -std=c17 -Wall -Wextra -Werror -fsyntax-only -Iinclude -Isrc/kernel -Ibuild/generated` 检查 `locale.c`、`shell_tools.c` 和 `shell.c`。语言/工具/配置快照开，`OS_CONFIG_LANGUAGE`、`OS_SHELL_RAMFS`、`OS_SHELL_FAT32` 各在 0/1 组合：8/8。
- 新检出上以已有本地宿主夹具 `nice -n19 bash locale-host.sh` 分别重编并运行 `enabled-native 1 native`、`enabled-tools 1 tools`、`disabled-tools 0 tools`。每组 full/missing/short/version/null/init-failure 六项均过，总 18/18、7,076 条断言，803 次 `lang system`。这是从本次源树重新链接的宿主二进制，不是仅重放历史二进制。C 路径 ASan/UBSan，未启用 LSan；Rust 为实际编译 `module`、`config`、`vfs_read`、TTY 输入和 RAMFS 等，无驱动或调度器实机验证。
- 实际配置服务、VFS 快照和 TTY/Shell 消费读取通过内存夹具调用，默认值和失败退回、两个 VT 后续语言联动、配置引用借还、旧语言保存/Live 分支均核对。配置发布、设置盘和设备状态由宿主提供测试替身；不能据此称已接通产品 DATA 载入或持久化服务。本次未发现可达的现有命令需修改。
- 初读时曾校验并重放历史宿主夹具，得到 18/18，未新链接当前树；其完整日志摘要未保留。最终以上述重新链接结果为准。原始日志不入仓，摘要见 TSV。

## 未覆盖的闭环

`defaults.conf` 当前用于离线系统文件树；现有内核有配置导入回调与只读消费端，但未接入部署系统的可信配置发布者。需先接入受控数据来源与显式重载，再验代次拒绝、失败保留旧值、未覆盖字段及通知。不得把可编辑 DATA 或 RAMFS 文件改成自动加载；未验收整个 S3-CONFIG 或 3A。

关键输出：
```
PASS full: 2728 checks, 396 lang system; config leases 2332/2332
PASS full: 2733 checks, 395 lang system; config leases 2336/2336
PASS full: 1563 checks, 0 lang system; config leases 1557/1557
```
