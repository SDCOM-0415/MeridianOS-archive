# 3A-3：RAMFS 新建普通文件的可选通知

2026-12-25 UTC，独立 Linux x86-64 容器。主仓 `2fb7dba68467824688af353e26769f3c19c3733d`，tree `1ca8758a223856492d551fe6f9e31fce3cb37dc2`，父 `fda5e571b61e4750f0ff4c62f8db1c50b5a00c45`。Rust 1.85.1、GCC 14.2、Clang/LLD 19.1.7，固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。

同时开启原有 `RAMFS_WATCH_SHELL=1 RAMFS_SHELL_COMMIT=1` 时，维护 Shell 的 `touch`、`cp` 成功新建普通 RAMFS 文件后，释放 RAMFS 借用再通知既有订阅，使用实际规范目标路径。一样能被内核中已订阅该文件、该直属父目录的可信消费者接收。活动文件不是被复制的来源；目标已存在依旧拒绝，已有文件的 touch、不成功的创建、mv、rm、目录操作或持久卷行为不变。写入、保存与已有 VFS 通知不重复发布。默认两个相关选项仍关闭；只开 WATCH 的行为未变，无新 ABI、文件权限、内容持久化或序号共享。

## 宿主证据

- 旧版独立台架 778 断言：`cp /src /d`、`touch /d/new` 正常创建而不通知，是原设计边界。根代理用新断言对照同一主仓父树，普通保存通过，预期 `cp` 创建通知时旧版失败；不是已发布版本违反其原合同。候选初测六项实际行为通过后，旧帮助文字预期导致测试失败；修正夹具并用最终树重跑，不隐去前次日志。
- 真正的 `os_tty_receive → os_shell_poll → RAMFS → VFS → EventSet`，不定义 `OS_SHELL_HOST_TEST`。仅非本题的时钟、设备与硬件调度由隔离夹具给定，无外部设备或磁盘。C 端 GCC ASan/UBSan，Rust 产品对象不插桩。根夹具 `bash run.sh <single|multi|page|old> all <scenarios>`，共 38 组；各组数 9/13/13/3，总断言 676,757 / 796,769 / 17,677,737 / 2,534（分页计入逐字节页清零）。覆盖规范目标、不通知原文件、同名冲突、重复触碰、满表失败、父目录一次通知、爷目录与兄弟隔离、旧 ACK/槽位以及旧模式静默。正常写入、编辑保存、VFS 转发、草稿、语言与页后端回归仍过。
- 独立复核入口 `bash verify/profile.sh`，最终树四槽 GCC、四槽 Clang -Oz、四槽分页、单槽无语言、旧 WATCH+MULTI 各 12/12/12/10/3 组通过；各 1,030,419 / 1,030,419 / 19,967,647 / 883,344 / 2,376 断言。启用模式另做每种命令各 512 次，合计 1,024 个不同新标识、初始内容代次 1；256 次合并提示，两个同名订阅和直属父目录的最终事件代次均 1,025，复制源一直为 1；过期 ACK 不清新事件。另覆盖 glob、草稿拒绝、满 32 项后重试、分页分配失败、127 B 父路径 / 159 B 全路径及超长不截断。三语帮助涉及 27 个非 ASCII 字符，全在现有 504 字形表内。

## 构建与双固件

`LC_ALL=C TZ=UTC nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`。默认、紧凑（`RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1`）、双开、双开加四槽分别干净构建，各通过 23 项工具测试。BIOS Live 依次为 1,019,904 / 1,031,680 / 1,029,120 / 1,030,656 B，四槽余 1,024 B；上限未变。默认 7 项产品逐字节与父版相同。紧凑 6 项二进制、PDB、BIOS 与 USB 也逐字相同，但 ISO 原始 `cmp` 不同，未记为相同：不同宿主 umask 使 13 个 Rock Ridge PX 模式字段的大小端副本共差 26 B。两份只读 ISO 的可见内容提取后 `diff -qr` 相同；没有变更镜像、文件内容或加大上限。

04:55:31–04:55:43 UTC，独占 QEMU Q35 TCG、单核 256 MiB，SeaBIOS 与 OVMF 逐个启动四槽版同一原始只读 Live ISO，无网络或硬盘，OVMF 变量临时副本。两台各执行 16 条 COM1 命令，用实际 PS/2 组合键切换两个 VT。TTY2 的 `cp /src .//d` 与 `touch /d/empty` 令 TTY1 各提示一次实际路径；目标冲突、重复触碰和再次查看没有新提示。两次均正常关机（ACPI S5 与 UEFI ResetSystem），退出码 0，ISO 零写、零 flush，摘要前后相同。两张真实画面核对后只留 SHA，不上传图片或 ISO。未启动单槽、紧凑或 USB、未接持久卷或真实设备；内核父目录订阅只在宿主实测。未标记 S3-EVENT、S3-VFS 或 3A 完成。
