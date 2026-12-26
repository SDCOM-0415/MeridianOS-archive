# 普通前台命令与受限登录提供方：联合构建及严格离线封装

2026-12-26 UTC（北京时间 12 月 27 日）。归属主仓提交 `919a3af4d217179c3cc4b4a83da54792b3873a57`，普通前台命令树 `572a8ebd346ec5b37da9ad4989936eead1204eae`。试验额外叠加未发布的独立登录候选 `1f0e3655ff312b88d1731294334e82ddbcb305c5` 的增量，实际测试树为 `3e1d2b54a8a88199b1443e448e1414f3f9b9ee88`，不等于归属提交源码。**只证明无批准模板可联合构建、封装与复核；不证明已经签发普通会话、启动来宾或保存 HOME。**

## 边界与合并

- Linux x86-64 独立容器，Clang/LLD 19.1.7、Rust 1.85.1、Python 3.13.5、GNU objdump 2.44。没有 QEMU、硬件加速、联网、实盘、账户与批准文件；无可报告的来宾截图。使用工具提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的已校验缓存。未启用诊断补丁、额外设备访问或任何测试签发者。
- 从独立索引依次反向重放双盘、单盘 HOME 得共同树 `c1da2d680134f6f99274eaeb131d6b23df2f815b`。将登录候选相对该树的 26 处文件变化加至普通命令树，与先在登录候选上依序正向重放单盘、双盘 HOME、存储服务停止、普通命令，结果树完全相同。只在 `docs/installed-session.md` 和 `src/resources/resources.mk` 同时有改动，位点互不相交；两侧差异均通过 `git diff --check`。
- 登录策略、密码处理及 logind 相对原登录候选未改动。进程委派、命令和调度代码相对普通命令树未改动。编入前台程序不能代替会话原始 `CHILDREN` 许可。双盘 HOME 私有库未登记为来宾可写设备。

## 方法

在空构建目录、人工 q35 部署目标下操作。始终保持 `INSTALLED_LOGIN_PIN=0`；启动前后均无批准文件，构建也未传相应 Rust 授权配置。单独审定的测试输入全部来自本轮构建，不读取任何盘内标识或账户。

```bash
profile=(PROCESS_TASKS=1 SERVICE_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 \
  NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 \
  INSTALLED_AUTHORITY=1 INSTALLED_LOGIN_FILES=1 PROTECTED_CONSOLE=1 \
  INSTALLED_PS2=1 TRUST_RDSEED=1 INSTALLED_LOGIN_PIN=0)
m=(make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328)
"${m[@]}" "${profile[@]}" INSTALLED_LOGIN=1 INSTALLED_COMMAND=1 installed-root-programs
"${m[@]}" "${profile[@]}" INSTALLED_LOGIN=1 INSTALLED_COMMAND=0 installed-root-base
"${m[@]}" "${profile[@]}" INSTALLED_LOGIN=0 INSTALLED_COMMAND=1 installed-root-base
"${m[@]}" "${profile[@]}" INSTALLED_LOGIN=1 INSTALLED_COMMAND=1 installed-root-base
```

第一次构建及恢复后，分别用同次生成的严格工具 `mrd-installed-programs` 按 `manifest`、`pack`、`check-system`、`seal`、`verify-system` 顺序核对布局 A、B。每次使用新 0700 目录，接收核对另在新目录。Shell 取 `native-mrdsh-command/mrdsh`；`/bin/mrdargs` 独立绑定，不增加角色。这里的 A/B 只指 D-029 交接计划及封装，不制作分区、不加载账户、不运行 ELF。

## 结果

| 登录 / 前台命令 | 部署内核字节 | logind 字节 | 结论 |
| --- | ---: | ---: | --- |
| 开 / 开 | 760832 | 7711 | 通过，包含两档真实目标对象与配套用户程序 |
| 开 / 关 | 743424 | 7711 | 通过，未链接命令专用符号 |
| 关 / 开 | 698880 | 14258 | 通过，未链接登录提供方入口 |
| 再开 / 开 | 760832 | 7711 | 恢复后内核和 logind 的 SHA-256 均与首次一致 |

主机未提供 `llvm-readobj`，改用 `objdump -f -p`、链接映射和实际文件 SHA-256 复核。联合模板为 x86-64 EFI 应用，包含登录登记、普通会话来源、程序借阅、调度预留和映像封存。六个不同程序的 SHA-256 均可在 PE 中核对；未把整个 ELF 当成 PE 内嵌程序。前台 Shell 16384 B，mrdargs 5714 B。两档各五步离线封装均通过，切换后重复结果逐行一致。

```text
PASS combined login=1 command=0 expected symbols and executable pins
PASS combined login=0 command=1 expected symbols and executable pins
PASS combined login=1 command=1 expected symbols and executable pins
PASS identical base and service returned after both toggles
PASS A receipt rechecked independent recipient; no disk or identity inputs
PASS B receipt rechecked independent recipient; no disk or identity inputs
```

SHA-256 摘要（不附模板、原始日志或脚本）：

```text
3e1bee6bbbc236a3517e4314bc6f44c27aad93d40021b394ff1b5ab75308d5ac  kernel.base / restored
72c395d3315d152ca59a31aff2a0aa8a3fc26d434f2384685343f5d53ef1c38c  logind / restored
c7756218ab8a36a2ffaedff0451beb41d0ed0115cc4cc0f6caaf71fb7441284a  system.manifest (1680 B)
0f03fc2283761775fdaa5941ef47704714bc187a2de74f4a770f0b8c4d1ebf5c  sealed A
e0ee6ea822c5e8b2c4e76987fcd746e01f2ee3ff8f06058493365b4dad271488  sealed B
e961e722483f8181c31cbd60f8a6c2e19603a19088360db9210effad1f291749  PASS  command.log
b9c4809f1264ebc262715193010a2e44044827642b757fcf28a4e32e1260fee6  PASS  env.log
55099ab0b159c9403d3208554b53decc8a96a6038ed7cbdb79cae836cc02b7f4  PASS  joint.log
d3541473f89add7937011be4b4e539c9f199d1245a5746ace91016a5455bea1e  PASS  login.log
353fce92b52be6aeb56ed428ccd8b024885c25a5082191b4767c66af5ec59031  PASS  offline.log
62ffc278e2cc09f382ec723285e9e132e29a2ce5b3f7e435e77e2ab0418a1505  PASS  pe.log
353fce92b52be6aeb56ed428ccd8b024885c25a5082191b4767c66af5ec59031  PASS  received-after-switch.log
ae453de3130eb85201632e9e5c1b4e5529558496a143356b90902cb2721cc903  PASS  restored.log
96715ece1327d3745a86abc8f921a5295302aaae8761224bc5ce0e69264ad413  PASS  toggle.log
```
