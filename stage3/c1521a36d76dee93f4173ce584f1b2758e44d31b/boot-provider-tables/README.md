# 3A · 首任务失败时区分已登记的提供者表

2026-12-28（UTC+8）。主仓提交：`c1521a36d76dee93f4173ce584f1b2758e44d31b`。基线 `66d1765ae56614a87f866e976d28b3bd8a1075c5`，独立候选树 `f16479997dbb5ccdb0eedd929311efd347c665f8`。仅宿主状态回归、编译和未封装模板静态核对，非启动或登录验收。

## 结果

- 已冻结并完成登记的签发者仅在一次首任务预留尝试已因终端或凭据失败，且不存在组和子任务时，观察两张表是否存在。不读取表内容，不调用提供者，不把登记当作预留成功、认证或就绪。凭据失败却无终端登记视为矛盾，保持静默。失去观察条件不抑制既有退役。
- `src/boot/installed/main.c` 未变；原有的失败原因提示、撤销调用、`init not published` 仍依次存在。只在撤销调用内，原退役结束、守卫释放后，视情况追加一行固定的 `registered provider tables:`。静态对象也核对了释放 BUSY 和恢复抢占先于日志。未实测来宾屏幕或串口行序。
- 真实可信凭据提供者未接入。未构造或登记替身，不产生批准材料。未运行部署、QEMU、真机、PS/2、认证、挂载或服务启动；无截图，不勾路线图。

## 复现与范围

环境：Debian 13 x86-64 云容器，GCC 14.2.0、Clang/LLD 19.1.7、Rust 1.85.1、GNU Make 4.4.1、NASM 2.16.03。不使用虚拟化加速。宿主和 UEFI、裸机 Rust 同版本，按目标选择相应 sysroot。

在具备基线 Git 对象的候选工作树执行 `python3 /path/to/provider_tables.py`。脚本抽取原版和候选撤销函数、未改的 access/console/retire 和新观察函数。只为独立宿主夹具提供空值存在位、退役计数与守卫事件，不含真实任务、认证表、终端或调度器。两档为 rustc -Copt-level=2 + GCC -O2/UBSan 和 rustc -Copt-level=z + Clang -Oz。每档 512 个存在性/阶段组合 × 10 个状态（含未知值）× 5 个入口条件。原版和候选最终字段逐项相同，进入退役闭包的 5,120 组均退役，并复测重复撤销静默；其余入口拒绝、非监督者、不可停泊、正忙四类共 20,480 组无更改无输出。仅 6 个一致状态分别输出四种固定标签，记录时已结束借用，退役先于释放和日志。

```text
PASS old/new=25600 guard_denied=20480 retired=5120 repeat_no_log=5120 quiet=25594 static_labels=1/2/1/2 post_drop=yes
```

构建命令（各档均使用同一工作目录，RUSTC 按目标选择 sysroot）：

```sh
make -j3 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 EARLY_ELF=1 EARLY_RUN=0 EXT4_PROBE=1 SHELL_LOCALE=1 INSTALLED_MOUNT_TRACE=0 $profile installed-root-programs installed-root-base
```

- old-off：基线 `INSTALLED_AUTHORITY=0`。候选依次为 final-off（同配置）、final-on（`INSTALLED_AUTHORITY=1`）、final-tty（另开 `PROTECTED_CONSOLE=1 NATIVE_STREAMS=1 NATIVE_HANDLES=1 NATIVE_SESSIONS=1 PTY_PAIRS=1`）、back-off（恢复 old-off 配置）。
- 核对 `build/installed-root/kernel.base` 的 PE 节表、静态字符串和 `boot/{process,main}.obj`。五档 .mrdroot 均逻辑 256 B、原始 512 B 且全部为零。两个授权档各含四种静态标签，其余档不含。候选关闭及回切的 PE（含调试标识）和 process.obj 均与基线逐字节相同；独立 main.obj 仅 COFF 时间戳不同。两个授权档均用 `llvm-objdump -dr --disassemble-symbols=os_process_boot_revoke_v1 build/installed-root/boot/process.obj` 检查退役和释放顺序。未运行 Live。

## 先前试验与失败

未采用的初稿树 `e3c83c1de0c7cf4683b94a139248e6d285bdd2d1` 使用单独查询与 C 入口日志。每档宿主纯分类 51,200 组（6 组可见）、输出选择 80 组通过，关闭/开启可链接，但关闭档 PE 的 CodeView GUID 有 8 字节变化（.text 一致）。因此改为原撤销守卫内观察并移除该查询，最终证据只算上面的重测。初稿 tty 配置（在 final-on 参数上仅追加 `PROTECTED_CONSOLE=1 NATIVE_STREAMS=1`）漏传两个必需开关，被构建系统拒绝，未生成该档模板；最终补齐前置项复测。原错误：

```text
Makefile:561: *** NATIVE_STREAMS=1 requires NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1.  Stop.
```

## SHA-256

```text
ca9ee5a3fdc1f8a2a880ac645173a948d0039956f92ce33a6a3fa19e0bb47804  provider_tables.py
e08805395d79273ea9a92af36bb97124d762d116fd9a3d7f93b3d6d52de6b96f  matrix-final.log
afc2b7d523f2d0ea43de90c8ce28e44e2cd706371235145868e4a523b8e8517d  old-off.log
68a5185fd8b4e3e9d8328012b31a3d74ee7d22332b20d224609ed04e958a54a9  final-off.log
2e73acfdafdfe50da88102d0293f92f897688c93c88c2ccdcdda2c8c2809b081  final-on.log
2ce080c36e4b6f6cfdfbccdae17b84dadcb4544d2b895df8c044788617c1d4fd  final-tty.log
95497a910dc79e13ee72e63b0694e501c570b83b8e77eddacdcf71f20ed1c777  back-off.log
be123d33adb424e7b12726942bf73b8c4189726dcb7a71b907465b664a56ba48  static.log
0d0f76833f205ea131d719018f25c08b56be07f54015ea5d9a939737691d23f7  order.log
0667494cdc79e81d01e54bda2d4b9046ebfa931b383087a3e124d01ce01896c5  old-off/kernel.base  624128 B
ca540a26d4b36383e5b3f4e7c817bcca9714ea32990102e7805f274ad5e9525c  final-on/kernel.base  648192 B
85d8dcbada19a9667b20149dc908323f8313dd4ef65705cfbf9c450358bc488e  final-tty/kernel.base  668672 B
b6cca293412ac2800baa2bec0ac02c40c47b3a3468e2f60df933fff7e5ccede7  superseded/matrix.log
68a5185fd8b4e3e9d8328012b31a3d74ee7d22332b20d224609ed04e958a54a9  superseded/new-off.log
2e73acfdafdfe50da88102d0293f92f897688c93c88c2ccdcdda2c8c2809b081  superseded/new-on.log
96204689aa7e465149b2d11be3b05736213d58ae585bf582cf9f349529a050aa  superseded/new-tty.log
```

根代理独立检出并应用补丁，Git 树一致。重跑两档各 25,600 组结果一致；独立宿主完整日志 SHA-256 `97cbd3d6616f282de632a0e16d67772c81478b20879402f56be79aabca51295b`。
