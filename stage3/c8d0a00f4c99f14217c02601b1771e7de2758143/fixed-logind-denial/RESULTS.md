# 固定 logind 启动拒绝与部署接线复核

主仓 `KSL-SERVER/MeridianOS`，提交 `c8d0a00f4c99f14217c02601b1771e7de2758143`，tree `65a066786de01acb1af56f9cf42613f2ffe4a790`。2026-12-31，Linux x86-64 本地容器，Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2.0、GNU objdump 2.44、Python 3.13.5。

**仅验证现状和拒绝路径。** 真实编译的主仓固定程序对象、未封存 PE 和入口 COFF。未执行裸机入口汇编、真实用户/内核切换或来宾；未用 KVM、QEMU、VMware、独立核准介质、设备、账户或凭据。没有截图。该拒绝与原挂载首读超时是不同阶段，不证明旧超时成因或修复，不能作为服务就绪、登录、Shell 或任何路线图条目的验收。

## 复现

在上述主仓干净检出中运行，S 指向本目录。Rust 按目标选择同版 x86_64-unknown-uefi 和 x86_64-unknown-none sysroot。PS/2 独立核准配置未提供，保持关闭；未设置设备或授权替代。脚本仅供此构建复核，不作跨版本符号表断言。

```sh
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 \
  NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 INSTALLED_AUTHORITY=1 \
  INSTALLED_LOGIN_FILES=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_TRUST_RDSEED=1 INSTALLED_LOGIN_WORKER=1 \
  RUSTC="${RUSTC:-rustc}" installed-login-owner installed-root-base
python3 "$S/linked.py"
bash "$S/check.sh"
```

## 结果

- 链接成功。未封存 kernel.base SHA-256 `483e4f43b9c7a019913391ed3d4167f31e4f57c5b6e5e2ae585252c6e9fda075`，main.obj `f3a1ba6b30c85a97179c6269305dd42c912496f04f5face6f2784ec3880e35bd`，固定 logind ELF `b66ed5589733e04578595a09ad704182778e13f1dc94db3b5a7b19645d1f2c56`，该程序实际 native.o `f08f77a2dc1a665c609e37b632129806cb0c8068a1b401917aa76419c20df416`。
- COFF 重定位及 PE 直接跳转核对：main 只登记终端和服务授权者；能看到 init 尝试、核验轮询，不代表核验任务已启动。未见直接调用、跳转或原样 64 位地址嵌入的符号为 os_process_login_source_v1、os_console_{source,vault,begin,capture,submit}_v1、login_owner::{register,review}、verifier_v1::{reserve,submit,take}。os_process_boot_credentials_v1 有一处直接调用，位于没有找到直接调用者的 login_owner::register 内。静态观察不排除任意间接分派，另核对主仓源文件：无实际 SourceV1/BackendV1/BrokerV1 实现，无安装会话来源登记者。即使另开 PS/2 档，设备也不能替代 Vault。
- 实际 `build/native-logind/obj` 的 native.o、liblogind.rlib、libfirst_account.rlib 和两个 SDK 对象复用，不修改产品源。宿主只替换 SysV 调用适配器与启动输入，检查调用方向、句柄及长度；普通、提供 READ、错误流写失败三例另逐字核对诊断文本，其余仅核形状；非预期操作立即失败。GCC/Clang 两档仅插桩 C 夹具，均用 GCC 的 UBSan 运行库链接。两档各 15 个用例全部按预期拒绝。提供 READ 能力与未提供时均按源码顺序走 INFO、PID、RECV、TICKS、错误流 WRITE 后返回 5（夹具断言操作和次数，未单独断言 RECV 与 TICKS 的先后）；没有 READ 或 READY SEND。另测启动前 STOP、断流、错 PID、异常控制消息、时钟上界和失败、句柄冲突、诊断写失败、启动块截断、错参数、私有参数非零、零时钟频率及缺少操作。不是已登记认证服务的启动测试。

```text
os_process_boot_terminal_v1 address=26029b call/jmp=1 from=23aef3
os_process_boot_authority_v1 address=263e73 call/jmp=1 from=23af0a
os_installed_verifier_poll_v1 address=281720 call/jmp=2 from=23b225,23b272
os_process_login_source_v1 address=25a308 call/jmp=0
os_console_vault_v1 address=273031 call/jmp=0
os_process_boot_credentials_v1 address=260364 call/jmp=1 from=288f0c
_ZN11login_owner8register address=288d50 call/jmp=0
_ZN11login_owner6review address=288fd0 call/jmp=0
case=0 result=5 calls=5 stderr=1 ticks=1 recv=1 read=0 send=0
case=1 result=5 calls=5 stderr=1 ticks=1 recv=1 read=0 send=0
case=2 result=10 calls=4 stderr=1 ticks=0 recv=1 read=0 send=0
PASS: 15 fixed-program denial cases, including READ offered vs absent and STOP.
```

## 初次夹具失败及完整日志摘要

- 第一次宿主测试：GCC 15 项通过；Clang 默认链接缺少 `libclang_rt.ubsan_standalone.a: No such file or directory`。改为 Clang 编译夹具对象、GCC 链接 UBSan 运行库，未关闭插桩。第一版静态脚本把 map 的节说明当作地址记录，`ValueError: invalid literal for int() with base 16: '.text'`；限定 16 位十六进制地址后通过。这两项是夹具失败，不是主仓运行故障。
- 完整日志 SHA-256：

```text
130ded045bddc0c64d3ca86fe5a54cd3110f56895f0fabf5b0e1564daf7a84c7  baseline.log    构建通过
55cd7623cdd1cb0b206489c71ac8600dd99b028dac94de1ea0efad2df5502bd8  baseline.sha    产物哈希
d87f3ab9e21c8e72ecf643a01bad37a7d88f1ba1b47801bb151638d9c294247b  entry1.log      Clang 运行库缺失
4268d5ea3776cb7fd07697298532649901dbc5bf4efdbf5c7fc0b7e5cee08f4f  entry2.log      双档各 15 项通过
dbf7e1b22e1b327ddef9e191c9db78fb8b1abeae9e4d59cc60f571b1e63dd028  linked1.log     map 解析失败
c30afd322088a1c360d27f261c128c865bc3ebc8d126fd584ddb6caa3f48499b  linked2.log     直接引用断言通过
```

## Independent repeat

The root repeat used the clean c8d0a00 checkout. Results: 15/15 per compiler. Entry log SHA-256 4268d5ea3776cb7fd07697298532649901dbc5bf4efdbf5c7fc0b7e5cee08f4f; links report SHA-256 c30afd322088a1c360d27f261c128c865bc3ebc8d126fd584ddb6caa3f48499b. Both match the initial successful logs. No guest boot or acceptance.
