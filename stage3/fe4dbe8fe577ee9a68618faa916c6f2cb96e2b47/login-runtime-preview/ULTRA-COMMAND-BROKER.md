# 受限登录接线与普通前台程序：联合构建复核

2026-12-27 UTC，Linux x86-64 独立容器，Clang/LLD 19.1.7、Rust 1.85.1、Python 3.13.5、GNU Make 4.4.1。**仅验证候选源码可合入、可编译及离线程序清单；没有启动系统、读写设备、输入账户、签发会话或验证持久性。** 没有 QEMU、硬件加速或来宾截图。两个主仓提交均不含本次额外叠加的登录候选，以下结果只对所列实际试验树成立。

## 来源及范围

- 主仓 `8b328733aedf6b536ba30abf233a9359a6414c47`，树 `1ce0c01bc161475c099a9ebb0169c4cecaedc17f`。复核此前的登录组合变更能在 `919a3af` 重建 `3e1d2b54a8a88199b1443e448e1414f3f9b9ee88`。从此前组合中分离调度时隙与 PS/2 轮询两项独立改动，**不编入**这两项或诊断补丁，保留登录接口、原设备和原调度。与前台/IPC/HOME 上游变动仅在 `src/resources/resources.mk` 同文件，两个位置偏移 22、48 行，无重叠。24 路径纯登录增量 SHA-256 `b42822b60d12716f804dfe908bdfa80ebef6381255c833517c891522c33aebae`，叠加后树 **`50a3e50f7868fb4571d55f30157dce39841aff3f`**。
- 追加核对主仓 `fe4dbe8fe577ee9a68618faa916c6f2cb96e2b47`，树 `34dcb5917e8d74418ea99d5b907199a070c72afc`。其 11 项双盘变更与上述 24 路径无交集；用两个独立 Git 索引交换叠加顺序，均得 **`d71c90341ff9bf8958ffbbf510507fe94993277e`**，`git diff --cached --check` 通过。
- 每个构建从独立、空产物目录开始，使用同一受控 q35 编译目标，不从磁盘获取标识。部署均为 `INSTALLED_LOGIN_PIN=0`，未提供批准文件、账户或授权回调。常规版使用 Makefile 校验的工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。目标 Rust 使用各自配套的 x86_64-unknown-none 与 x86_64-unknown-uefi core。

## 命令及结果

```bash
m=(make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328)
p=(PROCESS_TASKS=1 SERVICE_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1
   NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1
   INSTALLED_AUTHORITY=1 INSTALLED_LOGIN_FILES=1 PROTECTED_CONSOLE=1
   INSTALLED_PS2=1 TRUST_RDSEED=1 INSTALLED_LOGIN_PIN=0 INSTALLED_LOGIN=1
   INSTALLED_COMMAND=1)
# 50a3e50f：默认档；联合档首次误选 BUILD=joint，遭可复现规则拒绝，改独立检出。
"${m[@]}" all check
"${m[@]}" BUILD=joint "${p[@]}" INSTALLED_COMMAND_IPC=1 INSTALLED_OUTPUT=1 installed-root-programs installed-home-pair-libs
"${m[@]}" "${p[@]}" INSTALLED_COMMAND_IPC=1 INSTALLED_OUTPUT=1 installed-root-programs installed-home-pair-libs
# d71c9034：前台档，不开 IPC 或 HOME 输出接口。
"${m[@]}" "${p[@]}" installed-root-programs
# 两档均在独立 0700 目录，按主仓 docs/installed-system-manifest.md 暂存同次构建的发行文件。
"$tool" manifest < "$system_plan"
```

- 50a3e50f 默认 `all check`：surface、boot-map、tty、console、shell 及 Python 23 项通过。常规内核映射没有登录代理、子项收件箱或 HOME 输出登记入口。单测内的模拟固件行不是 QEMU 启动。
- 联合档首次命令未进入编译：`Makefile:45: *** REPRODUCIBLE=1 requires BUILD=build. Stop.` 未改 Makefile 或关闭可复现要求，另用独立目录通过。
- 两档用 `objdump -f -p`、链接映射、SHA-256 和同次构建的严格 `mrd-installed-programs manifest` 核对。各 6 个不同 ELF 的摘要均在本档 PE 中，不内嵌完整程序；5 个角色及独立 mrdargs 经真实规划器核对。只生成并复读系统清单，未创建或封装部署记录。

| 实际试验树 | 部署 PE | logind | mrdsh | mrdargs | 清单 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50a3e50f 前台 + IPC + 输出桥 | 774144 | 7711 | 20480 | 5971 | 1680 |
| d71c9034 前台 | 759296 | 7711 | 16384 | 5714 | 1680 |

```text
d763ce9d0852aa1435642cee5f5acf2ff4d815b5660f2b662dc0599838b75579  50a3e50f kernel.base
5988147356a9963ac136c3c6bde7093ab98c1d4467bcef1b89d8d3cbe57d9e34  50a3e50f system.manifest
2ea347c2ee47509b9f09780321672aed8f991b3428ddde90c4e97382444919bc  d71c9034 kernel.base
068332fc60c2a2c6af89207c01f2eb68bdadffaba44147238d90eb1c55a90ab4  d71c9034 system.manifest
```

- 50a3e50f 以 `make -n INSTALLED_LOGIN_PIN=0 <单项>=1 installed-root-base` 分别单开 `INSTALLED_LOGIN`、`INSTALLED_OUTPUT`、`INSTALLED_COMMAND_IPC` 均按缺少依赖拒绝。两档分别对 102 个 COFF 目标做 `nm -gu`，未发现 IPC 策略或 HOME 提供方登记的外部调用；联合档额外构建三个独立双盘库，未把 HOME 写提供方链接进只读模板。
- 无独立批准时，登录策略拒绝，不能越过 init 前的准备检查。即便另有合法登录，前台仍要求原始 CHILDREN，收件箱另需常驻策略，HOME 控制方向另需受信提供方同意。未提供这些授权。未测试设备输入、挂载时序、普通抢占、会话和跨重启文件；不可据此标记路线图。

## 完整日志摘要（不附原始日志或产物）

```text
d143d6e204fa8216ad2dc4a3e69abb3dd090d91247538318a2b582f046c4677d  apply.log  PASS
a0af236f8513ff62f141320c481e779fc578738ca71bb6de74807d47df26c5c8  env.log  PASS
c036de359f2f5038e58c990ba221d8ae9a0c8d283efcca622b388a56dc7e1721  default.log  PASS
95746e3e8337058390cac4bc5657673a7984606473b61e96b2e3dd8939b07502  joint.log  FAIL (invalid BUILD; corrected)
53e3027579e210e6d9d183447a513f7316e724a5553a581380cd3c21a509d496  combined.log  PASS
c8777486a2d38e878b34c99e38863dbc00023f75c651724f33c244d684f08f9a  latest-command.log  PASS
b7aac61d86170f8efd1a564ea438b625233a923cbb7fe2a49edc386022141ece  gates.log  PASS (3 expected refusals)
11215674bcc117c6033aa2937b277a1113aeef8b2a5b1de4e4ddcad8b7b6a653  offline.log  PASS
```
