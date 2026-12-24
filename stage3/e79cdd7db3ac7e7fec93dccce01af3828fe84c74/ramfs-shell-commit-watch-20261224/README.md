# 3A-3：RAMFS 维护 Shell 的提交后通知

2026-12-24 UTC，x86-64 云容器，Linux 6.18.64、rustc 1.85.1、Clang/LLD 19.1.7、GCC 14.2、NASM 2.16.03、GNU Make 4.4.1。主仓 `main` 提交 `e79cdd7db3ac7e7fec93dccce01af3828fe84c74` 与验收树完全一致；本地候选 `bcb0613fc9ce35005357e225fd8dbb5ec373ab48`；树 `dd6e8d79ec43234ea112fe2969b57ee4c1496c15`；本地父 `a7b15504707440b0fda9a929e1a6340c31652a18` 与主仓 `93b70fe89804e27bf6f189646c2413ac5c08acd4` 同树。

## 功能与边界

`RAMFS_SHELL_COMMIT=1` 需 `RAMFS_WATCH_SHELL=1`，二者默认关闭。只在 RAMFS 维护 Shell 的 `write` 和 `edit` 的 `:wq` 已成功提交后，沿已发布节点的父链记录规范绝对路径与是否新建。回执限当前调用的栈，释放 RAMFS 锁后才经内建 v1 适配器更新显式订阅。不从提示文字判断成功，不在 VFS 已有的通路重复发布。等值保存可提示重读，不递增文件内容版本；仅新建通知直属目录。未开放新命令、通用发布接口或权限。提示可合并，未持久化；离线期间不补发。不含 `touch/cp/mv/rm`、持久卷、用户进程、并发多核或真实设备；不是整个 3A-3 或 3A 的验收。

## 串行宿主验证

独立夹具使用真实的 `os_tty_receive → os_shell_poll → Shell 文件模块 → RAMFS`、C 模块服务表、Rust 注册表、VFS、EventSet 和计时器。未定义 `OS_SHELL_HOST_TEST`；台架替代物理控制台、调度器、时钟、配置和页来源，不代表真实抢占。C 端 GCC `-O1 -fsanitize=address,undefined -fno-sanitize-recover=all --param asan-globals=0`，关闭泄漏检测；另用 Clang `-Oz`。Rust `--edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=2`，未加消毒器。验证按实测配置拆分，不合并作独立用例数。

- 三开（`RAMFS_WATCH_SHELL=1 RAMFS_SHELL_COMMIT=1 RAMFS_MULTI_WATCH=1`）两编译器各 10 组、792,504 个断言，含逐字符检查。每轮交替两 VT 共 4,096 次：`write` 1,365、`:wq` 1,366、VFS `echo -o` 1,365；文件内容版本 4,096、两个文件订阅各 4,097。较旧 ACK 返回 STALE，不清除下一提交。2,731 次维护 Shell 回执均能重获 RAMFS 读访问；VFS 写未二次进入此回执。
- 满 32 项后 `:wq` 连续失败 5 次仍保留草稿；另一 VT 释放一槽后保留其优先权，重试只成功和通知一次。覆盖 `:q`、Ctrl+C、无效参数、占用、满盘、旧命令无误报。更新事件级别失败仍可查询刷新，模块借用槽满仍能发布，VFS 停止不妨碍保存；重启 VFS 不回放停用期间的写入。
- 真实父链在工作目录祖先改名后仍匹配，覆盖 `./`、`../`、连续斜杠、草稿祖先保护、同一文件和其他文件/目录独立订阅。127 字节文件路径、127 字节父路径加 31 字节叶名（含斜杠共 159 字节）正确；160/161 字节保存成功、不截断误配。英、简中、繁中切换通过，新增帮助涉及 25 个非 ASCII 字符，504 字形表均有覆盖。
- 单槽、无语言包 7 组，分页 10 组，旧 WATCH+MULTI 无新开关 2 组。分页覆盖 4096 字节、拒绝溢出行与分配失败，原文件不被截断。无新开关时 `write`、`:wq` 不更新观察版本，原 `echo -o` 仍更新。配置依赖错误 6 项、目标配置 4 组、文档链接与未变更勾选状态检查通过。
- **首轮失败（11-single-all.log）**：外部夹具选择 `SHELL_LOCALE=0` 却仍编入 `locale.c`，与头文件内联定义冲突（`redefinition of 'os_locale_init_v1'`）。仅更正夹具源文件选择，冻结产品代码未变；完整重跑见 12-single-all.log。

## 构建与容量

取已缓存且经 Makefile 逐项复核的固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。每条命令均为 `nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328` 加下列开关和目标。默认及三开为独立干净检出，两种旧配置在同一额外目录串行重建。

| 配置 | 目标 | 普通 PE / Live PE（字节） | Live 余量 | 结果 |
| --- | --- | ---: | ---: | --- |
| 默认 | all check iso usb | 477184 / 1019904 | 11776 | 通过 |
| 三开 | all check iso usb | 482304 / 1030144 | 1536 | 通过 |
| RAMFS_PAGES=1 RAMFS_TIMES=1 | build/live/bios-kernel.inc | 482816 / 1031168 | 512 | 仅布局通过 |
| RAMFS_WATCH_SHELL=1 RAMFS_MULTI_WATCH=1 | build/live/bios-kernel.inc | 481280 / 1028096 | 3584 | 仅布局通过 |
| 三开另加 VFS_EXT4_DATA=1 | build/live/bios-kernel.inc | Live 1033728 | −2048 | **构建失败** |

默认与三开各运行 surface、boot-map、tty、console、shell。核对链接符号、Live 中内嵌的 PE、长度及校验和、普通 BIOS、ISO 内 3 处 Live、USB BIOS 与 FAT 两份 Live。默认与上一主线同树的产品比较，普通 PE、Live PE、普通 BIOS 镜像分别差 8、20、8 字节，仅 CodeView 标识及其派生的内嵌 PE 校验和不同。

**组合限制（15-combo.log）**：三开与 `VFS_EXT4_DATA=1` 同时启用超出 1,031,680 字节。原工具报告 `PE exceeds the BIOS payload limit (1031680 bytes)`，Make 返回 2。没有组合镜像或客机结果；保留上限和默认能力。单独启用 ext4 资料快照由前一主线批次验证，本批不把两种配置单独通过视为可合开。

## 独占客机窗口：8/8 首轮通过

15:41:45–15:43:39 UTC。同一把锁，按表中次序串行；每例首错即停、上限 300 秒；启动前至少 435 MiB 可用。静态预检与执行分别为 `bash verify/guest.sh --preflight`、`bash verify/guest.sh --execute`；仅已核准清单可执行。Q35 TCG、1 vCPU、256 MiB、`-nic none`，无真实设备。前四例沿用上述构建配置及固定工具的 `smoke-bios` / `smoke-uefi`；后四例以 `python3 -B verify/live.py <用例名>` 驱动三开产品。外部台架不随存档分发。

| 序号 | 用例 | 启动盘读 B | 合成盘读 B | 合成盘写 B / 次 / flush 次 | 结果 |
| --- | --- | ---: | ---: | ---: | --- |
| 01 | default-bios-smoke | 494080 | 4096 | 1024 / 2 / 0 | 通过 |
| 02 | default-uefi-smoke | 571904 | 4096 | 1024 / 2 / 0 | 通过 |
| 03 | enabled-bios-smoke | 499200 | 4096 | 1024 / 2 / 0 | 通过 |
| 04 | enabled-uefi-smoke | 571904 | 4096 | 1024 / 2 / 0 | 通过 |
| 05 | enabled-bios-iso | 1056768 | 512 | 0 / 0 / 0 | 通过 |
| 06 | enabled-uefi-iso | 1181696 | 512 | 0 / 0 / 0 | 通过 |
| 07 | enabled-bios-usb | 1047040 | 512 | 0 / 0 / 0 | 通过 |
| 08 | enabled-uefi-usb | 1094656 | 512 | 0 / 0 / 0 | 通过 |

表为 QMP 最后一次采样的累计值，非整机总写入量。每例均用独立 2 MiB 合成盘；启动文件和合成盘前后 SHA-256 不变。UEFI 的临时 OVMF VARS 确有变化，单列末态摘要，不计入上述两盘。

- **普通 smoke**：临时 BIOS 镜像或 UEFI ESP，双采样启动盘零写。每例合成盘仅在原有 LBA2 备份、写入、复读与恢复检查中新增读 2,048 B / 4 次、写 1,024 B / 2 次，无 flush；四例共写 4,096 B / 8 次。冷启、重置、双 VT、屏幕恢复、串口和 PS/2 均通过；结束时为原有独立日志中的预期 `#UD`。每例 7 个临时帧仅作校验，无 PPM 留存。
- **Live**：实际 ISO / USB 只读挂接，合成盘 `snapshot=on`。暂停、启动就绪、命令完成、取帧四次采样，两盘均零写、零 flush。启动后的读计数也未增加。COM1 输入与 PS/2 切换 VT，每例 68 步，合计 272 步。两个 VT 均订阅 `/box/x`；VT2 `write ../box//./x first` 提示规范路径；`:q` 后内容仍为 `first` 且无提示。`:wq` 与 VFS `echo -o third >> /box/x` 分别提示一次；VT1 收到合并提示，再次 `write` 正常。每例该路径提示共 5 次，无 VFS 重报。
- **满盘重试**：32/32 时 `write /new rejected` 和首个 `:wq` 均报满盘，不通知。`:p` 仍显示 `retained`；VT2 尝试写入同名文件返回 `In use.`，移除 `/f00` 后 VT1 重试并读回，`/new` 只通知一次。四例串口关键段：

```text
edit> :wq
RAMFS full.
edit> :p
retained
```

```text
edit> :wq
Saved in RAM.
RAMFS file changed: /new
TTY1 OS:/> cat new
retained
```

本地逐张核对四幅 Live PNG：BIOS 1024×768，UEFI 1280×800；同固件下 ISO / USB 末帧一致。均可辨识满盘、保留、重试、单次通知和回读。退出后锁可获取，QEMU 进程与临时客机文件均为 0，可用 495 MiB。无新增客机或重试。

[摘要清单](checks.tsv) 中 `guest/01` 至 `guest/08` 对应上表，`enabled` 为三开、`old` 为原 WATCH+MULTI、`tight` 为 PAGES+TIMES；VARS 初值为 `inputs/OVMF_VARS_4M.fd`。仅存两份文本，原始日志、图像、介质及外部夹具仅列 SHA-256 和结论。
