# RAMFS 新建回执：宿主检查与紧凑构建

2026-12-26 UTC，Linux x86-64 容器。基础主仓 72a38efa28a7bd8f46fefb770c903c5823c37aa3；v0.2.1 源码 91d2d0aa48b425426f7a978119df0b9b92e01ce2。新版本发布 SHA 与来宾证据另见主报告。本记录只覆盖宿主与构建，不能替代双固件实测。

两份旧源码的 RAMFS 文件对象均为 f26249f58fa897e613ac040cb72bf99693910513。v0.2.1 的发布工作流未指定订阅选项。默认 RAMFS_NOTIFY=1 是内核能力，不是终端订阅。旧版可执行 `make RAMFS_WATCH_SHELL=1 RAMFS_SHELL_COMMIT=1 all check iso usb`，在 TTY1 执行 `watchfile /a.txt`，TTY2 执行 `touch a.txt`，回 TTY1 按回车。按路径订阅的变更提示与本次新增的执行终端命令回执相互独立。未调整 FAT32、登录、用户态程序或磁盘访问。

## 台架

真实 `os_tty_receive → os_shell_poll → RAMFS`，未定义 OS_SHELL_HOST_TEST，保留产品模块表、VFS、EventSet；时钟、设备与调度由夹具隔离。`SHELL_TOOLS=0 SHELL_FAT32=0 INSTALLER=0`，仅保留 RAMFS 文件服务；“默认”仅指通知开关，不是默认产品镜像。产品 Rust 1.85.1 未插桩，C 端 GCC 14.2 ASan/UBSan（LSan 关）及 Clang 19.1.7 -Oz。

独立台架 `WORK=<工作区> bash runall.sh release` 及 `WORK=<工作区> bash runall.sh plain slim old multi page single`（执行顺序不影响独立进程）。plain 两个开关默认关闭；slim 另关语言；old 只开 watchfile 与多槽；single 双开单槽、无语言；multi 双开四槽；page 在 multi 上开分页。all/clang 对应两种 C 编译器。每模式分别运行 direct、matrix、stress 和适用的 creation、creation-full、creation-parent。

核对回显、回复和新提示符的完整字节。v0.2.1 新建 touch、cp 原本无回执，确认用户反馈。新版本检查下列回复：

```text
TTY1 OS:/> touch a.txt
File created in RAM.
TTY1 OS:/> cp a.txt b.txt
File created in RAM.
TTY1 OS:/> touch a.txt
TTY1 OS:/> cp a.txt b.txt
Destination exists.
TTY1 OS:/>
```

另覆盖简体与繁体、跨终端、复制到目录、通配符、源内容、文件名长度边界、编辑占用、32 槽满释放重试、分页分配失败及关闭回显仍出现回执。stress 每进程 512 轮，每轮首次触碰、重复触碰、首次复制、冲突复制与两次删除。订阅另验证解锁后回调、直属父目录与目标订阅。输入序列按台架发送次数统计；不都等于单条命令。

| 源码 | 用例 | 断言 | 输入序列 | 订阅提交回调 | 退锁确认 | 订阅路径提示 |
|---|---:|---:|---:|---:|---:|---:|
| release | 6 | 210996 | 6378 | 0 | 0 | 0 |
| initial | 54 | 1595208 | 38584 | 6640 | 6640 | 16 |
| direct | 54 | 1595208 | 38584 | 6640 | 6640 | 16 |
| combined | 54 | 1595208 | 38584 | 6640 | 6640 | 16 |

全部通过。release 为原版对照；initial 为首次回执候选（RAMFS blob 53971a5111e5e1956255fb8a4e0375f84c2a1bb5）；direct 为独立回执优化版（RAMFS blob 8c34a464d7b22cdd212ae08bd78ea674e354de7b），避免重复内联输出。combined 为加入 echo 后的实测暂存树 acdec258e891a0ed8147028cb609d9fd1c10a12a；不把日志中的父提交 SHA 当作已含改动的提交。

## 容量

工具 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da，LC_ALL=C TZ=UTC，umask 077。`nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1 all check iso usb`。initial 通过 23 项工具测试，Live 1,031,680 B，达到硬限。紧凑增量链接比较（同选项，目标 `build/live/BOOTX64.EFI`，objdump -h 与文件长度）：基础 1,030,656 B，五个中间布局对照 1,031,680 / 1,031,680 / 1,031,680 / 1,031,168 / 1,031,168 B，direct 1,030,656 B。未改变限制或默认开关。

把三个紧凑选项替换为 `RAMFS_WATCH_SHELL=1 RAMFS_SHELL_COMMIT=1 RAMFS_MULTI_WATCH=1`，对 combined 干净构建，23 项工具测试通过；安装 PE 481,792 B，Live 1,029,632 B。此记录未启动四槽来宾。

[完整日志 SHA256 与结论](NOTICE-LOGS.tsv)
