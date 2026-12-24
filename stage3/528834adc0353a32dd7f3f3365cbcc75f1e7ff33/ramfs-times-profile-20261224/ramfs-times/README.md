# 3A / S3-VFS 局部验收：普通 RAMFS 文件时间

2026-12-24 UTC，Debian 13 x86-64 云容器，Clang 19.1.7、GCC 14.2、Rust 1.85.1。未使用 CI。
测试源码 `7c49e8c97b9590b64349134ef4c59e2fbb70878e`，树 `c7226fe7a04e0c27803a81d02e80c21263c14a66`，父 `7f893bc2d85d939626df1ce405328bcf34ba2694`，工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`（固定清单核对）。结果不自动适用于后续集成树。外部夹具非产品；仅留摘要，命令为当次记录。

## 构建与差异

```sh
nice -n19 make -j1 tools
nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [选项] all check iso usb
```

默认、仅 `RAMFS_TIMES=1`、仅时间加外部探针 `-f Makefile -f ../verify/probe.mk RAMFS_TIMES=1` 均通过，含 5 项 C 和 23 项 Python（固件模拟用例不算实机启动）。Live 分别 1019904、1024000、1026048 B，距 BIOS 上限 1031680 B 余 11776、7680、5632 B。stock、probe 分别干净重建；两份默认的安装/Live PE 及两份 PDB、BIOS、ISO、USB 共 7 个文件逐字节相同。与父版相比默认 PE 等长但不同：.text、.rdata 变化，.data、.early、.reloc 原始内容不变；78 个 COFF 中 76 个可执行节与重定位一致（仅 ramfs.rs、shell_files.c 不同），30 个整个对象一致。build-times 是前缀改动前预跑，最终仅开时间取 build-times-prefix。单开时间与探针可执行节及重定位仅 shell_tools.c 不同，RAMFS、VFS、clock 三份对象完整一致。探针仅在外部编译时对该 Shell 翻译单元加读接口，不改变启动路径。

## 宿主

`ASAN_OPTIONS=detect_leaks=0:halt_on_error=1 bash ../verify/host.sh`：真实注册表、时钟、RAMFS/VFS、服务表与 Shell 路由；计数器、调度上下文、分配和错误注入为夹具。C 开 ASan/UBSan（asan-globals=0），Rust 未插桩。开启时间、通知、改名、条件删除、FD，页存储与条件刷新取 00/01/10/11。每组种子 318085，16384 步，共 65536 步；每组 `writes+renames=9207 rev=4627 frames=0`。另 34 组接口前缀与可空尾项用例通过：296/304 字节旧 VFS 表和 152 字节最短写入前缀正常，144 字节拒绝；旧 RAMFS 表无时间槽或空回调返回 UNSUPPORTED，失败有效输出清零。覆盖异常返回、无时钟、有效纪元零、回拨、失效恢复、INT64_MAX、重复写/失配、编辑期间读取、取消/首次提交、目录移动、改名替换、复用、页失败、4 KiB 快照和刷新命中。无用户态或磁盘后端。

## 实际启动 4/4 通过

`nice -n19 bash verify/guest.sh w1 stock/bios stock/uefi probe/bios probe/uefi`（Q35、TCG 单核、256 MiB，SeaBIOS / OVMF，无网络，只读 ISO 与临时 2 MiB 合成 Virtio 盘）。默认两组没有 xtime 命令；两组探针读真实 v1 时间，未单独启动无探针的时间版。四组均见 `MODULE unavailable id=6 status=-7`（可选 FAT32 不可用）、`Files: RAMFS (lost on reboot).` 和 `Clock: PIT Hz=1193182 divisor=11932 resolution_ns=10000151 wall=RTC (unverified)`。以下为两组探针相同的摘录（身份、字节版本、长度、支持位、周期 ns）：

```text
Time probe: 1 1 4 13 10000151
Time probe: held
Time probe: 1 1 4 15 10000151
Time probe: 1 2 8 15 10000151
Time probe: original snapshot closed
Time probe: 2 1 8 13 10000151
Time probe: 1 3 0 15 10000151
Time probe: missing, zero
Time probe: 3 1 0 13 10000151
RAMFS /  0/32 slots used; 1024 bytes/file; volatile
```

写入 one、持有读取快照、等值重写、重定向追加 two（旧快照仍为 one）、cat、打开编辑后取消、复制、移动、清空保存、删除及 touch 复用。查询不记访问，移动只改状态时间，取消保留编辑打开所记访问，最后 PS/2 df 回收全部槽。启动到命令结束两块盘 QMP 读数不变、写入及 flush 为零；结束后两盘及 7 项输入散列不变。见 summary.tsv，原始日志和产物摘要见 sha256.tsv。此次纯串口与 QMP，无截图；未测真机、USB 冷启、安装、POSIX 或磁盘时间，不能据此判定 UTC 精度、S3-VFS 或整个 3A 完成。

## 失败与限制

- host01：夹具漏禁 FAT32，链接缺 os_disk_auto_mounted_v1；补 OS_SHELL_FAT32=0。host02：`LeakSanitizer has encountered a fatal error`，环境不支持 ptrace 下 LSan；host03 关闭泄漏检测后通过，不能记 LSan 通过。初次 COFF 核对误将无文件内容的 BSS 计入文件，修正读取器复核通过。开关值 2、与 SHELL_RAMFS=0 组合按预期拒绝。
- `RAMFS_TIMES=1 RAMFS_PAGES=1 RAMFS_REFRESH=1 RAMFS_DELETE_NOTIFY=1` 的 all/check 通过，Live 1034240 B 超 2560 B：`PE exceeds the BIOS payload limit (1031680 bytes)`，未生成该组合 ISO/USB、未启动。此组合不受支持，未改上限。
- 另试单个 RAMFS 对象 `rustc -C opt-level=s`，text 24392 → 20074 B，但出现 len_mismatch_fail 和 memcmp 未决依赖，符号检查后放弃；不是已验证的链接失败，未纳入源码。
