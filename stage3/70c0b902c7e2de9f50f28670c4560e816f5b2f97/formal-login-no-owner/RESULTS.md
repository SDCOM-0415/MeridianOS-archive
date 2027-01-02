# 显式正式登录接线：缺少独立保管方时拒绝启动

- 日期：2027-01-03（UTC+08）；主仓：`70c0b902c7e2de9f50f28670c4560e816f5b2f97`；受测源码树：`53a4172d9a102e103b564a2549e7b4a3605046e0`。
- 环境：独占云容器，QEMU q35/TCG、1 vCPU、SeaBIOS 和 OVMF、离线、128 MiB 只读合成 GPT/ROOT A 普通文件。使用同一 EFI/Legacy PE，不使用真实账户、真实磁盘、批准对象或开发回执。

## 命令与结果

1. 常规 `make -j8 BUILD=<独立目录> all check` 通过，包含 23 项 Python 检查，控制台与 Shell 检查通过。普通部署及独立开发部署分别执行 `make installed-root-programs`，即使环境传入一个不符合接口的正式来源，两档仍可构建，PE 和链接表无正式启动符号/提示。
2. 完整保护配置 `VERSION=dev INSTALLED_FORMAL_LOGIN=1` 执行 `make installed-root-programs`。同时选择开发准入、输出、维护 RAMFS、维护 FAT32、安装器，或没有核验线程、没有原生标准流、目标为 `all` 或 `installed-root-base` 时，全部拒绝。环境变量缺失、两个非绝对路径、绝对路径不存在及适配器试图返回布尔值均被拒绝。该布尔值没有进入任何 PE。符合接口但**不登记**的测试源码只有 `pub(super) fn provision_v1(_: &mut super::formal_boot_v1::Registrar) {}`，不实现任何保管方能力。
3. 用同版 `mrd-installed-programs manifest/pack/check-system/seal/verify-system` 检查并封存测试 PE；隔离 ext4 工具 `e2fsck -fn` 及普通 GPT/ESP/Legacy 镜像回读通过。未改生产制盘工具，未生成 ISO。PE 756736 B：原始 SHA-256 `c6c8d4f37badcc35cb62cab583b9cd29b2abc86febec0f98875a1f7efee6cd02`，封存后 `e0da608f509e267e90084ca25dea9968189cce4614ceb06dff2e2652f0ac9d83`。
4. 运行 `python3 run-negative.py bios <只读测试盘> <结果目录>` 和 `python3 run-negative.py uefi <只读测试盘> <结果目录>`。两种固件都完成八个系统文件核对，隔离终端，因保管方未登记而明确拒绝启动；根卷未发布，未启动 init。QMP 全启动累计读 1671 / 226 次，写操作和字节均为 0，flush 0 / 6（全程统计，不归因到登录）。两次前后原盘 SHA-256 均为 `07cdb4ce5bbfc4586cb35c149a88b14f53924faacf89e41e86e2eef892075a27`。

## 失败和边界

早期编译因导入模块层次错误失败，改为真实 runtime 所在模块；第一次镜像辅助程序少传双固件配置和 GPT 库，未完成；随后一次镜像回读因测试 ext4 多出与预期清单不符的目录失败，更正夹具后通过。三者都没有启动来宾。没有任何正向正式启动/挂载、登录、会话、Shell 或 HOME 重启读回声明。历史根卷首读超时根因亦未确认。

## 原始日志 SHA-256（仅保存摘要和关键段）

| 原始日志 | SHA-256 |
| --- | --- |
| 普通构建与检查 | `d9b4352d87d0897228056618ccdc82a9d285819514e84796b8aa17e4cd52fc39` |
| 普通安装档 / 开发验证档隔离 | `c64cd66e450c6abf2512329e0485c1b3d124c00111f4b20551b24683732cec1c` / `b742ea372a3c5ba90acd3eb1851db553a14ed1e5dbd87e28b75110fd40950dc8` |
| 正式档编译 | `ac732ca8675b9de5ca0bad2f5b0fe3ed0065dd5156cd9f810ecfe357ff83fae0` |
| 首次编译失败 / 辅助程序缺依赖 | `a89075e96af0a12e2d6b4861bbeb86cad79dc9779251a8019f718d36f37e0206` / `d7fd948cbe45c7c6df0f479948d26faf3e3c64e300d48704f6796410a0eb7dee` |
| 缺源码 / 错接口（预期失败） | `9b10e5cbcff16267986d83f50d8623aa2edd56924cdf441164924fe34d2699a6` / `bc267a05ba2ae3de3efb6c73ccff8c708e3513851f1041239f6840dc71009b6e` |
| SeaBIOS 串口 / QMP | `619a5d6799bb685c82da75771deb0afbe3711e07fcf0b8146f98cd80a2f03a3d` / `3defccd04b45803e09e7a9b80e84ba53b9ced7f5da83c7cd08a70e6ff5e34dcb` |
| OVMF 串口 / QMP | `b3cc02757c4b67a2908f7db078aaa2d8090ff5a8e108ee67f1d1f8d593bc5067` / `091f88c1240fa3e6143cae7eba3948b4991d9f2e3f3ca115aef64949a9a5579e` |

占用终端后的拒绝终点见 [SeaBIOS](bios.png) 和 [OVMF](ovmf.png) 两张原始 PNG。相同关键串口段、失败归因和只读取证见 [excerpts.log](excerpts.log)。
