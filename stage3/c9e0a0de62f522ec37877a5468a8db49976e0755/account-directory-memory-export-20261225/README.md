# 3A-4：非敏感账户目录样例编码（宿主增量）

2026-12-25 UTC。归档对应主仓：`c9e0a0de62f522ec37877a5468a8db49976e0755`。首轮验证基线 `91d2d0aa48b425426f7a978119df0b9b92e01ce2`，候选树 `7bb6575a30417761b3664eb1357d3b6a633fdcb3`（本地提交 `85e6bdbcbd1c83b2daf1251ca8678d35d87415d2`）。随后将相同补丁重放于 `578ea4973f620b15060897bf89793b70e5d8d4c7`，得到候选树 `e1ef93ac0c718af86e272d13cbcbe934170c94f1`（本地提交 `066582f29438829187dd7372d6a2274806e0fbed`）。两轮 `git patch-id --stable` 同为 `4ee8f4636f3aaafe7e0a8af27fa46659039537a3`，唯一基线差异是上游 ext4 条件编译调整。若归档时合并其它变更，下文只证明上述两树，整合结果另记。

- 仅 `ACCOUNT_SEED=1`：32/40 字节的原有模块表前缀保留，48 字节表新增可信串行服务入口 `encode_seed`。按指定代次把已校验的目录编码为既有 MRDP:1 样例，组按 GID、用户按 UID 排序。成功只用返回长度内字节，其余清零；短缓冲或旧代次等错误清空有效输出，不改目录。最多 8 组、8 用户、23 字节名称、747 字节编码。
- 产品没有自动调用方。只返回独占内核内存中的非敏感样例，不访问 VFS，不写盘，不接用户指针、不授予权限。旧导入仍只在空表按文件标识和内容版本读取 RAMFS `/PROFILES.V1`。
- **未验证**：本记录无 QEMU、截图、冷启、真机或新启动流程。内存中停启账户模块后重读保留的 RAMFS 不是重启持久化。无正式账户库、附加组、凭据、登录或跨账户授权验收。未勾选路线图项目。

## 宿主与命令

Linux x86-64 容器，无虚拟机或物理盘。Rust 1.85.1，Clang/LLD 19.1.7，GCC 14.2.0，Make 4.4.1，NASM 2.16.03，Python 3.13.5，mtools 4.0.48，dosfstools 4.2，xorriso 1.5.6。Makefile 固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，使用校验过的固定缓存。单作业、UTC、C 区域，构建分别从无 build 的干净检出开始；工具缓存置于对应 build/meridian-tools 子目录，未预置编译产物。

```sh
umask 077
export TZ=UTC LC_ALL=C
# 从主仓源码根目录运行；E 为本批宿主夹具目录的绝对路径（不随本证据公开）；输出目录应单独新建。
T=$(mktemp -d)
CC=gcc   nice -n19 bash "$E/compile-host.sh" "$T/gcc" "$E/check.c"
CC=clang nice -n19 bash "$E/compile-host.sh" "$T/clang" "$E/check.c"
# 每个配置在独立干净检出构建；第三项紧凑组合仅在复验时执行
nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 ACCOUNT_SEED=1 all check iso usb
nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb
nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1 all check iso usb
# 首轮父树与首轮候选树的默认产物，只读比较；传各自 build 目录
python3 "$E/compare.py" "$BASE_BUILD" "$CANDIDATE_BUILD"
```

`check.c` 只替换控制台、计时、日志与调度上下文，块设备不可用，若触及几何查询则中止。内核注册表、账户实现、原 seed.c、VFS 适配与 RAMFS 均为实际源码。夹具通过现有 VFS 创建或条件替换**合成的 RAMFS** 样例，再走版本戳原导入；这些操作不是新增产品写路径。GCC 对 C 侧启用 ASan/UBSan（未启用泄漏检查），Clang 为独立常规编译，Rust 均无 sanitizer 插桩。

## 首轮结果和关键日志

- `buildhost-01/02`：依次做初次宿主编译和裁去无关模块的编译检查，均成功；首次仍沿用默认 Shell 头文件选择，第二次起显式关闭 FAT32、安装器、工具及语言包。
- `host-gcc-01/02`：夹具误将全部截断都预期为 FORMAT，第一次 `Assertion rc==status failed`，加诊断后 `rc=2 expected=258 gen=12291 loads=4096 rejected=8197`。原解析器对已有 `MRDP:` 但版本不全（长度 5、6）的情况返回 VERSION，未接受前缀。仅修改夹具预期，产品代码不变。
- `host-gcc-03`、`host-clang-01` 均通过。独立 qsort/snprintf 预期，覆盖共享名称/数值的不同命名空间、无引用组、最大合法 ID、所有 1…1024 输出容量及越界、缓冲区前后哨兵、旧代次、错误上下文、重复/无组/旧版本等失败保留、旧标识与版本、引用耗尽、VFS/RAMFS 缺失。两次相同结果，不重复累计：

```text
model: 4096 catalogues, max=747, capacities 1..1024, 32/40/48 prefixes OK
RAMFS: all 747 truncated prefixes rejected; stale/invalid/full/stopped providers OK
module reloads=4098 imports=4098 rejected=8955 name/id lookups=147544 guarded exports=21526
```

- `enable-01`、`default-01` 各自运行 surface、boot-map、tty、console、shell 和 23 个 Python 测试，均为 `OK / BUILD_PASS`。PE / Live / ISO / USB 字节数：开启 `479232 / 1024000 / 20269056 / 67108864`，默认 `477184 / 1019904 / 20260864 / 67108864`。Live 距 1031680 字节上限分别余 7680 / 11776。
- `compare-01`：默认链接图无 seed 符号，开启版有 encode/decode/seed_ramfs；文档链接、围栏、git diff --check、路线图勾选不变均通过。与父树相同配置比较，输出**不逐字节一致**。`compare-02` 复核：普通 PE、Live PE、Legacy、ISO、USB 分别相差 8、20、8、72、40 字节，全部落在 RSDS 标识或因此重算的 PE_SUM、El Torito boot-info-table 校验字段，未修改二进制。

## 重放复验与关键日志

- `rebase-gcc-01`、`rebase-clang-01`：重新编译并运行原夹具，均通过，日志摘要与首轮各自修正后的结果一致。再次核对源码差异、Markdown 围栏、账户头文件链接与路线图勾选，未新增验收标记。

- `compat-01`：同一源文件以前置账户目录条件编译段为界，核对四份内容。两基线的 ext4 片段在各自候选完整保留，重放前后账户片段逐字节相同。
- `next-01`、`next-default-01`、`next-tight-01` 均运行五个宿主测试目标及 23 项 Python 测试，均为 `OK / BUILD_PASS`。分别为：

|配置|普通 PE|Live PE|Live 余量|ISO|USB|
|---|---:|---:|---:|---:|---:|
|ACCOUNT_SEED=1|479232|1024000|7680|20269056|67108864|
|默认|477184|1019904|11776|20260864|67108864|
|紧凑（RAMFS_PAGES、RAMFS_TIMES、SCHED_TTY_BUDGET 同开，未开 ACCOUNT_SEED）|483328|1031680|0|20285440|67108864|

- `compat-02`：核对以上三组构建日志、清洁度、链接图，只有开启组含 seed 三个符号。以 `compare.py` 分别对照两轮候选的同配置产物（开启对开启、默认对默认），上述五种产物均仅有调试标识和相关校验字段变化。紧凑组合已到硬上限，不能据此推断它能再组合其它选项。
- 复验 ISO 和 USB 的 SHA-256 依次为：

```text
next-01 ISO 112cf27d955b4b322664f76df2224be53f079fd957df879737113715b538096f
next-01 USB dc627a837f022da6efda057a75ee9ee61cc46d4f33728ab22e7519667ff6236d
next-default-01 ISO ae6bef099a5388b7cf81667a1bfce677f013addd20e32caa46bf0759d66e3651
next-default-01 USB d6bc63883bf03ef5236e3cfa7014c6729b99d70158aafbe4d44cfe382b03f196
next-tight-01 ISO e21856d0c0d884b48dc77e17f9d5c9165aebf408d32eab66c852eb204a2ed883
next-tight-01 USB 2743aec3274fdbc1877df1ddd43b6466ecb1fc603cb098ef5d2da85f401c5170
```

完整日志仅保留 SHA-256，见 `logs.sha256`。
