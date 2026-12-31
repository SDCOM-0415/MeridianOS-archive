# 3A 私有驻留凭据登记：宿主与 COFF 试链

- 2026-12-31，Linux x86-64 容器，Debian 13.7，rustc 1.85.1，GNU Make 4.4.1，GCC 14.2、Clang/LLD 19.1.7，Python 3.13.5。未运行 QEMU、未用 KVM、无来宾截图。
- 基线主仓 `6ff38e18b254fd86617faecd9a372998a68a9d73`，最终候选树 `4b9530cfd70b4fb61b10b18db772cda399249c83`。复核最终主仓提交须比对相同源文件。此处没有使用任何生产核准件、账户或密钥。
- 只验证显式部署档中受保护登记、只读试读及凭据表回调的边界，不签发凭据、普通会话或启动许可。没有建立真实 Vault/核验线程、就绪组、logind 受限交接或部署介质；不表示通过 ROOT 首读、双固件或登录验收。

## 方法

测试脚本按同目录放在主仓树之外，`$suite` 指向该目录，`$out` 为独占临时目录。在候选主仓检出根运行；Rust 包装器仅为 x86_64-unknown-none 目标选择对应 sysroot，UEFI 与宿主用同版标准工具链。

```sh
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 \
  NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 INSTALLED_AUTHORITY=1 \
  INSTALLED_LOGIN_FILES=1 INSTALLED_MOUNT_TRACE=1 RUSTC="$RUSTC" \
  installed-login-owner installed-root-base >"$out/build.log" 2>&1
CC=gcc OPT=2 bash "$suite/host.sh"
CC=clang OPT=0 bash "$suite/host.sh"
bash "$suite/coff.sh" "$out/build.log" "$out/coff"
```

- 基线将目标换成 `installed-login-password installed-root-base`。另测 `make` 加上述进程、会话、流和授权开关，仅选 `PROTECTED_CONSOLE=1 INSTALLED_LOGIN_FILES=0` 或 `PROTECTED_CONSOLE=0 INSTALLED_LOGIN_FILES=1` 运行 `installed-login-owner`，两次均按预期退出 2，提示 `installed-login-owner requires INSTALLED_LOGIN_FILES=1 and PROTECTED_CONSOLE=1`。
- 宿主使用原始 `process.rs`、`protected_console.rs`、`reader.c` 与私有读端、登记库；链接包装器仅截获并转交原 `os_process_boot_credentials_v1` 的表。运行真实的设备、Vault、已安装会话源、启动终端及凭据表登记和启动前资格检查；宿主直接调用该表测试保留、绑定、复核、解绑、释放。**不是** 调度器实际发起的启动；模拟调度/存储代次、设备、VFS、账户和租约供应。测试设备、输入和会话表不允许认证或签发，临时记录用合成的非口令结构样本，未执行口令核验；测试程序不进入模板。
- 每个场景独立宿主进程，不复位常驻状态。最终 A/B 各 142 个场景，GCC + Rust O2、Clang + Rust O0 各 284/284。C 均 O2。覆盖拒绝缺设备/缺 Vault/通用会话或缺登录来源、冻结/晚登记/重复调用、错 D-029/五程序、账户及密码修订不符、代次变化、卷换代、视图失效、试读中撤销、内容相同但不同的核准对象、漏试读、身份/终端/标准流和后端快照失配、绑定后丢失、正常解绑、不可重绑、空或错误释放、失败回滚。两档均检查失败后不恢复，尤其是保留成功后首次 current 失效再释放两次也只清理一次。
- COFF 只用无实现的 Rust 调用者强制保留登记与试读，接收同一份模板链接命令，检查保留 `os_console_vault_registered_v1`、`os_process_login_source_registered_v1`、`os_process_boot_credentials_v1`、`os_installed_login_records_v1`、`os_installed_load_login_v1`、挂载代次、固定卷记录和五程序摘要符号，及 libcperciva 声明恰一份。无启动、无介质、无保管方实现。
- 初版与基线作字节比较时 `kernel.base: FAILED`，五个 ELF 均 OK。检查链接图确认显式登录文件及受保护控制台档加入了两项只读登记检查，**不应声称该档模板未变化**。6ff38e1 未封装基线 SHA-256 `580b97e40384058061dfa81c5c5534fdc050376080d70c7d1bd680a88dc78919`，当前候选 692736 B `7a08a8b1b4348d9141e612be39b931a6a28bbdbcab6b912c0d6f257d3d3a873e`。五程序与 6ff38e1 逐个相同。独立同版核准仍不可缺。
- 初版静态审查发现保留后首次 current 失败可能在迟到的释放时二次清理；候选改为共用一次性释放路径，按上述回滚场景重测。
- 候选一（树 `eed344122b5ac57273b18a4e6b62d4070a45a8bb`）初测 A/B 各 141 个场景均过，再以 `CC=gcc OPT=2 bash "$suite/host.sh" 87` 注入正常解绑后在途线程迟到复核。原 `Review::lookup` 已拒绝，但下一次空 worker 的隔离租约检查也失效，布局 A 报 `late review poisoned isolated shutdown`，退出 134，此次失败未达 B。最终候选区分正常解绑与授权失效，拒绝旧试读，不走后续工作线程回调；复核前后仍允许同一已隔离租约供顺序停机。A/B 各增加此一场景后均通过。
- 公开服务终端标签和内核私有终端租约不得互换，真实后端须按同代授权映射核对。

## 关键输出与完整日志摘要（SHA-256）

```text
layout=1 142 independent process scenarios passed; synthetic device and session deny; no boot
layout=2 142 independent process scenarios passed; synthetic device and session deny; no boot
COFF retained private registration and preflight. No provider, boot or approval.
```

| 运行 | SHA-256 | 结论 |
|---|---|---|
| 原 05b95a9a5f7dbcfa05f6f1b08dba7f347d0793b6 基线构建 | 2bd655951eda69c614f63dc7d3c15bf7d2faae40e737e5f8db16e44892d8efa6 | 通过，随后快进 6ff38e1 |
| 6ff38e1 同版基线构建 | 02be3929490a8bb37fce4487ca58db4f3bb0f76ec2be47defdc006c7141d6610 | 通过 |
| 初版构建 | e7ab605b79ac5ebcabf81363d186872dc7164e6a8eb3f6677708dfa8eefdcf07 | 构建通过，另做模板比较不一致，见上文 |
| 初版 COFF | 9de596cd9f2acc21a2d40cbaf696325f3f1955925fc9de2469554a62a273080b | 试链通过 |
| 候选一构建 | 42d2821c27864c93c7ed0b2718a18e3e6c4b564b91e7d6282361d9a0d496d621 | 通过 |
| 候选一 COFF | 761670555aa7615b67acd358668f9a0418ac2349c458b01030531401aa0b46c4 | 试链通过 |
| 候选一 GCC + Rust O2 | db10e10aea3b18d1c58f527fe91b1f7eb5b5903f4b033b3c776f42704a045c95 | 282/282 |
| 候选一 Clang + Rust O0 | a062f6ad773c8997534b176687792c49528ac4a7919a883ae11e8f7ba7c4af31 | 282/282 |
| 无读端、无受保护控制台两次，输出相同 | 6c5c550864ac7ffaec8646fcfd2ab939dd9e68e77f187441feedc65c4c8d0f40 | 均预期拒绝 |
| 候选一迟到工作线程负例 | b283309eb6a3b10f4c9d528d188dd52363882c3c128af9e1a6902d22816ca3cf | 失败，已修复 |
| 最终候选构建 | 42d2821c27864c93c7ed0b2718a18e3e6c4b564b91e7d6282361d9a0d496d621 | 通过；与候选一构建命令输出相同 |
| 最终候选 COFF | 7478571cff777f8fee8183b9ccfc013539623f1ee8c007d93182b3cf9aaeb501 | 试链通过 |
| 最终候选 GCC + Rust O2 | f1d590d5ce660575072564e9620903275e6ab4971eb8e383273a56dd905a3899 | 284/284 |
| 最终候选 Clang + Rust O0 | 783130daf3e3661da253638d00d8b59412503f57c37fd380b14ed8910fcfc5e6 | 284/284 |

## 主代理独立复验及实际主仓版本

主仓 `ae508cfbbdcd475010c7ca622d2aaa7468d76d71`，树 `465808e52e6ac15699afcfe879e571489e62b7bf`。代码与上述 v2 候选相同，主题文档另注明同代的公开关联标签不得替代真实租约。实际复跑 GCC O2 和 Clang + Rust O0 各 284/284，COFF 试链和 692736 B 未封装模板摘要与上述一致。独立构建全量日志 SHA-256 `d665b90b0bb88f2d14c9aedc1c47f4948ed295ed88d29108cb84ea7a57cda118`；两档宿主及试链日志与上表对应哈希一致。额外负例 `late-extra.patch` 在测试的独占临时副本中用 `patch -p1` 应用：正常解绑后拒绝迟到旧核验，若独立所有者更换或明确撤销，剩余隔离也不能复活。A/B 各 2 项，4/4；日志 SHA-256 `f715918440c2ee5d011a02809acc4c98a9ca51c69472085116548ce6cbe8035e`。未触发真实启动、认证或登录。
