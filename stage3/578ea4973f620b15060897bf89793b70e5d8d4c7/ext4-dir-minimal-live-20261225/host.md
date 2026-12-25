# 3A-3 · Live ext4 普通资料目录诊断与维护后端解耦

- 2026-12-25 UTC，隔离 x86-64 Linux 云端容器，单任务 nice 19；Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、宿主 GCC 14.2.0。无客机或硬件加速。
- 主仓对照 `91d2d0aa48b425426f7a978119df0b9b92e01ce2`（树 `5d470ca5f241f8a6bb41920c8099a2273d13d55d`）；本次测试候选树 `f775a51949ff773052de1ca913fa96d71e54c13a`，仅 `src/kernel/module_services.c` 条件分离，blob `82c5701ad6a1eedee75d0319df075206c3309626`。主仓归档提交见本目录名。
- `git diff --check` 通过。缓存工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的 10 项按 Makefile 固定摘要核对。

## 构建与失败复现

`nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [开关] build/live/bios-kernel.inc`。仅链接普通/Live PE 并校验 BIOS 布局。dirXY 为 `EXT4_DIR_DIAG=1 SHELL_RAMFS=X SHELL_FAT32=Y`（均为 1 时后两项默认）；off00 只关两后端，totaloff 在 off00 上另关 `EXT4_PROBE`；base 默认；compact 为 `RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1`。

对照 dir00 在 `Makefile:1325` 链接 Live 失败（make 返回 2），二者都由 `shell_tools.c:1311` 的 `os_shell_tools_command_v1` 引用：

```text
lld-link: error: undefined symbol: os_storage_ext4_dir_self_v1
lld-link: error: undefined symbol: os_storage_ext4_dir_diag_v1
```

候选 8 组均通过。map 核对两入口只出现在开诊断的 Live 里；00 组无 `os_vfs_` / `os_ramfs_` / `os_fat32_` 符号。每组 Live 内嵌的普通文件与该组实际普通 PE 及其 cksum 一致。

|开关|普通字节|Live 字节|距 1,031,680 B|原树对照|
|---|---:|---:|---:|---|
|dir00|355,840|783,872|247,808|链接失败|
|dir10|423,936|919,040|112,640|未跑|
|dir01|442,880|956,928|74,752|未跑|
|dir11|477,184|1,025,024|6,656|尺寸相同|
|off00|355,840|777,216|254,464|尺寸相同|
|totaloff|328,704|723,456|308,224|未跑|
|base|477,184|1,019,904|11,776|尺寸相同|
|compact|483,328|1,031,680|0|尺寸相同|

对照通过的四组，普通和 Live 的 `.text` 分别逐字节相同，检查两级 PE 的 CodeView RSDS 标识及内嵌普通 PE 的校验字字段后，未见这些字段以外的字节差异。紧凑组无剩余空间，未增加任何体积上限。

## 宿主合成模块

实际 `shell_tools.c` 的 `ext4_dir_diag` 子命令、两个 C 适配器、`probe_init/fini`、Rust 路径检查及模块注册表，配内存中的合成模块表、存储代次与输出收集器。`rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=2` 分别编译 `src/kernel/module.rs --cfg os_module_stop_diag` 和 `src/kernel/ext4_probe.rs --cfg os_ext4_dir_diag`；`gcc -std=c17 -O2 -Wall -Wextra -Werror -ffunction-sections -fdata-sections -fsanitize=undefined -fno-sanitize-recover=all -Wl,--gc-sections` 链接宿主夹具，Live、工具、ext4、目录与停用观察开关开启，两 Shell 文件后端关闭。

- PASS：目录列表 65 次（`file sample`）、自身元数据 65 次（`inode=13 generation=7 uid=0 gid=0 mode=0755`）。代次变化、非公开、IO、身份异常返回 -16/-15/-7/-16，不输出部分结果；嵌套目录参数只报用法；停止探针后两命令均报 -3，重启后恢复。
- 134 次提供者调用中，持借用时停用均被拒绝，退出后均无借用残留。没有注册 VFS、RAMFS、FAT32。未触发磁盘读写，没有对实际 ext4 介质、客机、双固件启动或挂载作出结论；不构成根卷部署验收。

## 全量日志 SHA-256（原文不入库）

```text
18a2071ed617e88aa57961e8940d824b121c7b2faf467cf5ad54d5a0cbaf6227  after-base.log
8a5bdf3694c946df5bddc403b2b9cd3cc8e8aa5cff7ad86cb9b7c49c8b5d7f08  after-compact.log
2fe09a5d98817f2637744463d0a34392c9031946ba74733eae4d907d76cf5e7a  after-dir00.log
4d08256f687d1fd8d676563ae23e9c3f7cb1fad07c86fce4108187087412f4fd  after-dir01.log
1c16d2fa0458f8340ffe1343615bbaf02186a1dff49f714a083909254bd6a282  after-dir10.log
c23039bc5a51d7dced1b1b4e9b89e52a8ca89e791b2ec147025e05da69ad85fe  after-dir11.log
8edf5112cfb81e67f1ab7f2a130d543db17b98646b5f3386c566a36651c55e19  after-off00.log
4c5d5abdeaaf204527b81797cfe5041ed58a4731675af528b24f4e6c7bf72453  after-totaloff.log
18f8d62dc6b3d3664643deffa780f7b46c6b88635fb3aa68c46e6a8437c42b80  before-00.log
8416cd6dd0d42f759ea50a5f21c56c95cf9955e78cac88ee167fc5edefca81d4  before-base.log
3de1749b899f79deb6198fbb5cd7e699ee23fd7adf85656143dce870c10b74a7  before-compact.log
f358e40b9cbfad27510578b8b68e4ba72dcbb9e3190dc1d3a7446d9572b9179d  before-dir11.log
e1ebf3c79e112f77c78b7240a992b74ec02a45572f995b2a5a9a7e14eb09fa62  before-off00.log
824d2d25ec891e5315c19804222ea11b89bf3e90bfb102460b1c35569e995089  host01.log
1c9213088ec06a6ba333eca5a1d862cbdd09f9b50c4631292bd6047883177d40  pe-review.log
```
