# ROOT 首读：同版未封装候选与独立核准前置检查

2026-12-31 UTC+8。主仓 `dea1489d2a4c23db646de3f2ef76b700d24e5eec`（树 `83894771292a8756110d98cc18e24211f9c0253a`）。隔离 Linux x86-64 云容器，Rust 1.85.1、Clang 19.1.7、NASM 2.16.03、GNU Make 4.4.1，仅宿主。**没有有效部署指令、封装回执、可信输入设备、账户、凭据或启动介质**。未运行 QEMU、固件、磁盘、init 或 mountd，未验收到首读、READY 或登录提示。未勾路线图。

## 复跑和结果

在该提交的干净检出根目录，T 为这四个脚本/辅助源码的绝对目录，W 是尚不存在的独占临时目录。使用仓库工具链，含 Rust 的 x86_64-unknown-uefi 和 x86_64-unknown-none；本机仅对裸目标使用相同版本的独立 sysroot，其他 Rust 调用不改。

```sh
bash "$T/build.sh" "$W"
python3 "$T/host_prereqs.py"
```

- 构建通过：`VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328`，在服务任务、原生标准流、部署授权、受保护控制台、受保护文件读与首读跟踪档编译 `installed-root-programs`。启用宿主严格读端 `INSTALLED_ROOT_IMAGE=1` 不等于运行制备；未选 PS/2 目标、RDSEED 信任或双固件封装。复用生产 install_pe、early_elf 解析，PE 无多余尾部，256 B 槽连同对齐填充均为零，内嵌 early 与独立文件一致，五个静态 ELF 各不相同且均可解析。
- 九项拒绝符合预期：空和缺行的 MRDSYS、MRDROOT（4）；verify-system 无回执、无效长度与空摘要（2）；Make 缺事先批准的 PS/2 目标，首读跟踪或登录卷读档缺授权配置（3）。命令分别退出 1 或 2，隔离接收目录未产生文件。这是参数与配置拒绝，不证明运行时认证有效。
- **宿主前置条件未通过**（退出 1）：普通用户身份符合要求，但本环境所见 `/usr/bin/sha256sum` 不属于 UID 0；`/usr/sbin/mke2fs`、`/usr/sbin/debugfs`、`/usr/sbin/e2fsck`、`/etc/mke2fs.conf` 均不存在。按 `src/resources/root_image.rs` 的固定路径检查，仅查静态元数据，不执行这些工具。PATH 里的替代程序不满足这一限制。应在符合要求的可信 Linux 制备端单独复核，不能降低属主或权限要求。

## 候选摘要（仅供比对，不是 MRDSYS / MRDROOT 计划或核准）

| 角色 | 字节 | SHA-256 |
|---|---:|---|
| kernel | 692736 | d4b18d1a1bfc268f5c47c696e5806aee2e5496c055317d356daaf899a09f43d8 |
| early | 4112 | 0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32 |
| shell | 20480 | 504ed33f21ab3c117c4effc60fbe6a634fcafee0ffc5b60369cab78756162a26 |
| defaults | 41 | 9c1217a510b4470bf879d1d2bc0105d23ebbbcd5076204ddb2e1c5c86cf9dbee |
| device | 7685 | 8cb88de7388e9e346b20c4f08acc20858dda41a88130c05321aa27de9e609162 |
| init | 8401 | c59d7578fdf6024cf86fc0d0ce33cd4ab22508be9ed6eb76d9ea8415b9de67f3 |
| login | 14258 | 3a462155868b84dfff0376db7fc9d62eb092ab8dcc9646b9643ffad869b5134f |
| mount | 7868 | c9f30d1ef19f79209bde4645f41a47d1bfe76755b058b62fc23f23efaae8eaa9 |
| license | 11358 | c95bae1d1ce0235ecccd3560b772ec1efb97f348a79f0fbe0a634f0c2ccefe2c |
| tty | 38130 | 4916e84fdd4dff6352956f11854cba35950d874b17b92e04d64ca8463f98686e |
| strict-tool | 4911480 | 8887f0dd14ca54580a36cc4be162dcf56daa68b84c0240c05686a62be078e2f8 |

## 仍需独立确认的内容

1. 本次不需要个人密码、现有系统盘或远程凭据。先完成正式受保护记录载体、真实保管方／凭据后端、会话来源与固定 logind 交接。当前 `--dual-image` 仅制备旧格式空 HOME，`--preflight-login-volumes` 要求另行核准，且只检查空目录，不交付可登录的卷。
2. 事先由独立部署方确定隔离机器、唯一可信输入输出通道和熵源策略，预分配磁盘 GUID、ESP PARTUUID、ROOT PARTUUID 和文件系统 UUID（B 另含 HOME 的两项）。预先确定同一只读目标的几何；如选 A 小盘则 262144 个 512 B 扇区、ROOT 从 LBA 129024 开始。PS/2 构建须按事前核准的主板与 ROOT 标识重建，不能从候选卷反推。实际 ROOT 和 HOME 应与核准内容一致，账户启用、当前修订、受保护记录比对依据、防回滚和即时撤销来源均应独立于盘上自报值。
3. 在**最终同一构建**上单独核对版本、模板、早期镜像、五个程序和三种资料，形成 11 行 MRDSYS 计划；复核系统清单后单独保管含 kernel、early、manifest 长度与 SHA、ROOT 及 HOME 布局标识的 6 行 MRDROOT 计划。另在封装后审核封装 PE 的完整长度与 SHA，并通过独立渠道交接。不能拿本表、本轮构建或接收件给自身授权；改变程序、配置或部署模板后须重核。

## 日志 SHA-256

```text
4b5fc2dc5c324b75617ec5150eecb8f79a6be58f92ecf984c048694616f8b577  run/build.log
cf9655b1a93eb167aa8c0e3c1fc58a81c4f031c1c17056ccb271dfae7862284c  preflight.log
605cf0421482a83417636c97d562bb4820dccc3fe98b0eb399e1a8cdfaeaf36d  host-check.log
a2513e20846a348ff1e232d6b1137d9a6f4d24b2c23de1fcc81817bd4f987c59  host-prereqs.log
```

前两项为通过的构建与预检。后两项分别为首次宿主路径元数据检查与可复跑的完整静态检查，均发现宿主先决条件不满足。未产生画面。

根代理以同一源码、相同受保护终端／记录读取／首读跟踪档独立重编（不启用纯宿主制盘目标），未封装 PE 的长度与 SHA-256 相同。复跑生产解析与 9 个拒绝均一致。全量日志仅留 SHA-256：初次遗漏原生标准流前置档被配置保护拒绝 `668148317c19094aa091bf70c020862a0f370bd15db5adcb611042adcdf896bb`；修正档位后成功构建 `6548107886b95b23cba84373e7a22e63d93638f74950abf80b93f7b199a97949`；复验 `691b3dfb60d0579e78eba9a08d54c5717353634d57fe1e68a3598127251b84a1`；宿主工具检查 `a2513e20846a348ff1e232d6b1137d9a6f4d24b2c23de1fcc81817bd4f987c59`（预期以拒绝结束）。
