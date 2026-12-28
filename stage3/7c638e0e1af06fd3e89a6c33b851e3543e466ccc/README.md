# 3A-4 · 部署登录请求的单次随机取样（宿主）

2026-12-28 UTC，主仓 `7c638e0e1af06fd3e89a6c33b851e3543e466ccc`，实测树 `69f2eca8fedb77d890c90bb9849f1232d44b8ff4`，对照 `a6dd1d9a722036a8ea7dc86eb1061a911d31f70b`。Linux x86-64 容器，Rust 1.85.1、GCC 14.2 + UBSan、Clang/LLD 19.1.7、NASM 2.16.03；工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。本批只检查构建、宿主拒绝和原服务功能。未运行 QEMU/真机、无加速或截图；没有正式授权、登录、用户进程或磁盘验收。未用口令、登录核准或替代随机源，没有记录任何随机样本。

## 复核命令

主仓根目录，标准 SDK/内核工具链已就位，`tests` 指向存档仓的 `tests/installed-login-random`。部署开关仅用于离线链接未封签模板，不批准任何平台。默认和关档另在对照树运行。

```bash
m=(make -s -j3 REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798416000 VERSION=dev)
p=(PROCESS_TASKS=1 SERVICE_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_SESSIONS=1
   NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 EXT4_PROBE=1
   INSTALLED_AUTHORITY=1 PROTECTED_CONSOLE=1 INSTALLED_LOGIN_FILES=1)
"${m[@]}" all check installed-root-base build/live/BOOTX64.EFI build/live/bios-kernel.inc
for maintenance in 0 1; do
  for deployed in 1 0; do
    "${m[@]}" "${p[@]}" TRUST_RDSEED="$maintenance" INSTALLED_TRUST_RDSEED="$deployed" installed-root-base
  done
done
"${m[@]}" "${p[@]}" INSTALLED_TRUST_RDSEED=1 INSTALLED_DEFAULTS=1 INSTALLED_HOSTNAME=1 \
  INSTALLED_MONOTONIC=1 INSTALLED_COMMAND=1 INSTALLED_OUTPUT=1 INSTALLED_COMMAND_IPC=1 installed-root-programs
bash "$tests/run.sh"
python3 -B "$tests/phase.py"
```

## 结果

- `all check`、默认部署、Live PE/Legacy 布局通过，含 5 个宿主程序和 23 项 Python 测试。测试框架中的 QEMU 字样不是来宾启动。7 项 `make -n` 预期拒绝：2、空值、仅维护档、缺授权、缺记录、缺终端、缺原生标准流。联合档后切回部署开、关均与本树首次对应产物逐字节相同。
- 部署模板（字节）：默认 559104；受保护关 681472；仅维护随机 685056；仅部署随机 687616；双开 688128；联合档 723456。六档的 `.mrdroot` 逻辑 256 / 原始 512 B 全零，BearSSL 许可各一份。仅后三档有请求接口和私有目录表；双开未重复链接 HAL 或生成器。部署开档 SHA-256 `9d9812db689126972c8369ce4a90070a00bd81559d4928ad677436923bd4c304`。
- 与对照树相比，默认 PE、BIOS 镜像、部署默认、受保护关和仅维护随机各只变 8 B CodeView 标识；Live 1019392 B，变化为自身及内嵌维护 PE 的标识各 8 B 和内嵌 PE 的 4 B `cksum`。独立核对校验值 2690627101 → 3744235301。代码未变；两段 BIOS、early、Live 布局、五个用户程序共 9 件逐字节相同。
- 两套宿主编译各用同一部署目录、真实 Rust 注册表、空进程/控制台账本及原 HAL；仅模拟调度上下文，卷选择在访问介质前拒绝。容器暴露的 RDSEED 路径可初次播种。负例只注入无源、重试用尽、源错误，均不激活私有表，存储、ext4、VFS 和 PTY 仍激活；四档均无通用随机表。每档 305 种无效绑定 × 3 种上下文，两编译器共 7320 次拒绝，16 B 槽清零、相邻哨兵不变、实际生成次数为零。活跃引用阻止停止，归还后可停止，重复归还被拒。
- 另一个进程只走原维护模块表，不含部署登录路径。每组 256 次请求仅播种一次；第 257 次在原服务真实重播种后成功，或在上述三类失败注入时拒绝、清除状态、输出不变且不再生成。该测试不评估硬件熵强度或快照安全。
- 两档 Rust 优化分别抽取三个实际状态转换闭包，按 7 个阶段 × 16 组布尔条件核对 336 个转换及重复调用。只有抽象条件与整数交付标志，不含核准、取样或服务。晚期复核/归还失败合并为假条件，验证已消费的请求不会复用；不代表真实授权下执行了成功交付或实际撤销。真实成功交付仍待独立保管方、凭据来源、受限核验交接和工作线程。

## 关键结果与全量日志 SHA-256

```text
catalog mode=0 active=1 required=3 pty=1 generic=0 unregistered=915 draws=0 seed_calls=1 clears=1
catalog mode=3 active=0 required=3 pty=1 generic=0 unregistered=915 draws=0 seed_calls=1 clears=2
provider-only mode=0 reseed=accepted generations=257 batches=2 clears=1
provider-only mode=3 reseed=refused generations=256 batches=2 clears=2
```

首次宿主夹具未传 `MERIDIAN_NATIVE_CLOCK`，第二次缺外围链接项（`os_installed_stop_v1` 等），均未进入执行；补用本次构建的 clock ELF，所有不会调用的外围符号改成一旦误调用即终止。首轮对照检查早于仅维护档重建产物就绪，报 `FileNotFoundError`；重建核对 SHA 后复测通过。未据此更改主仓或掩盖差异。

```text
896c6ff2cdcefcf0ef204a2d334bd8cfa1e06cb9644174e3750a383e8fb5c46f  baseline.log
119e2d6fc1e19b378133c80c47b046c082e160f9a0e6a68902b7dbefc2f2d10c  candidate.log
06b48f694ea57ce47b08bdf844769c70a43cb72eaf3e29291327d487448eeab0  live.log
0ed7682045ac1441315680dab65df593b4ee9945771aee97e1eda3409933abe8  matrix.log
bc842bc3a0e9a54a439df74b054bf36123185c8418c86f7c26f53756f2104eac  host/build.1.log
9b90b00f11048be92e207c240f56e3ad42a34b893e8a2145347b9f9cdd56e31b  host/build.2.log
cefb4a40665e75eca910fb264e67f67f041754435a23b28f1e6a09a0ec012034  host/build.3.log
f4a4fd27f992d91ece928db4fc46a24c14fa0d27d1efb6461ca37fff76b1975f  host/build.4.log
f4a4fd27f992d91ece928db4fc46a24c14fa0d27d1efb6461ca37fff76b1975f  host/build.5.log
e4ba7cc6957cc00d770ff1843ae73787e3125e8c52948cc5b780907a7ce4ec71  phase.log
e5bec1767daf544d6e7877dfebbbe2e1e3db6996d19a63e8f2d643e05c8235b2  trust-repeat.log
2b495b141b24c18cb43dd41d4e2de5f7540483bf5391808a20ff1fb25c9893b4  verify.log
034df5db5cc4193910044c5d43c235ddaa7c0b1f5864a908a84a30062366d9c1  verify-final.log
```
