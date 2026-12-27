# D-029 五程序离线工具名与首读观测构建（仅宿主）

- 2026-12-27 17:26–17:31 UTC，Linux x86-64 隔离容器。交付主仓提交 `908fae699b862dc7e278dcc424115bb2dd1a15c3`。基线 `679e376583a9a0f02961668de20850629134627f`；候选树 `2938b7b1c6d78532a6f3f5dc0cddf761299db94e`。
- GNU Make 4.4.1、Clang/LLD 19.1.7、Rust 1.85.1（宿主、UEFI、独立 none core）、NASM 2.16.03、xorriso 1.5.6、mtools 4.0.48。已有 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 缓存按 Makefile 检查 11/11，再执行 `make tools`。未启动 QEMU，无加速、无截图。
- 仅校验源码可公开构建的未封装模板和工具。未提供或读取部署计划、独立凭据、注册材料或卷，未运行任何目标 ELF，未生成密封 PE 或测试 ISO。

## 构建与 CLI

```sh
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
    EXT4_PROBE=1 EARLY_ELF=1 EARLY_RUN=0 SHELL_LOCALE=1 \
    PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 \
    INSTALLED_AUTHORITY=1 INSTALLED_MOUNT_TRACE="$trace" \
    installed-root-programs installed-root-tool
build/installed-root/mrd-installed-programs </dev/null
build/installed-root/mrd-installed-root </dev/null
```

基线干净检出 trace=0，候选同目录 trace=1→0；再从候选索引干净导出，照主题文档省略四个默认开关，trace=1 单独构建 `installed-root-programs`，再执行 `make installed-root-tool`。三次候选都通过。RUSTC 选择本机配套的 none sysroot，其余使用原工具链。

**复现失败：** 修复前严格工具无参数时写出 `mrd-installed-root: usage: mrd-installed-root manifest < system.plan`，空输入的 manifest 也误报通用工具名。修复后两条首行分别为：

```text
mrd-installed-programs: usage: mrd-installed-programs manifest < system.plan
mrd-installed-root: usage: mrd-installed-root manifest < system.plan
```

每次候选 2 个工具 × 2 种调用名（原名、offline-tool）× 8 种空输入（无命令、manifest、pack、check、check-system、seal、缺参数的 verify、verify-system）。三轮共 96/96 按编译档显示正确诊断；退出码均 1、标准输出为空、空工作目录未产生文件。既有核验和成功路径未更改；没有正向审批，故不测正向封装。

## 格式和边界

- 每档五份 0444 单链接 ELF 经同源 `meridian_elf::deployment_program` 全部通过：mrdsh 16,384、deviced 7,669、init 8,377、logind 14,258、mountd 7,852 B。PE 不含任一完整程序。另核对 defaults.conf 41 B、LICENSE 11,358 B、MERIDIAN.RSC 38,130 B，运行 `build/live-resources/mrd-resource check < build/live-resources/MERIDIAN.RSC`。上述八个输入及 early.img 在各次构建 SHA-256 一致。
- `install_pe::locate` 检查完整文件与首页，两者返回相同唯一槽；RVA 0x491000，正文与对齐块全零，.early 精确匹配 4112 B。下表仅比较公开空模板，不能代替部署依据。

| TRACE | kernel.base 字节 | 槽文件偏移 | 余量 (B) | SHA-256 |
|---|---:|---|---:|---|
| 0 | 643584 | 0x9c400 | 388096 | 3bedb19aa26ec3a3f10ce19bddbc99daadb4e78b27006c3b5b04e5e888f029a5 |
| 1 | 645120 | 0x9ca00 | 386560 | 371842a4fc634ed8e599d719db9aea4caa5676503524eb20596d639f80e8ece3 |

- TRACE=1 才含首读日志标记。两档 PE 分别与同档复建一致；同一开关下不同构建目录的宿主工具二进制摘要不同（各含本地构建路径），未宣称宿主工具跨路径复现。固定工具 `bios_image.py layout` 检查 PE，NASM `-DBOOT_CD=1 -f bin -Wall -Werror` 单独编译 mbr.asm、stage2.asm，分别 2048、16384 B。仅核对 SeaBIOS bios-256k.bin、普通 OVMF CODE/VARS 4M 三份本地文件 SHA-256 及介质工具存在，不代表固件已启动。
- `make -n INSTALLED_MOUNT_TRACE=1 INSTALLED_AUTHORITY=0 installed-root-programs`、无接收凭据的 `make -n installed-root-iso` 均按预期退出 2，前者要求授权档，后者要求独立接收信息。文档 157 条本地链接、18 个代码块闭合、所有 sh 示例语法及 `git diff --cached --check` 通过。
- 同盘 A/B 共用本档空模板，不是两个编译配置；实际交接须分别核准。当前基线部署入口没有注册认证后端的调用，开启观测不提供终端、认证或服务启动权。未验证 A/B 根卷、首读超时、服务就绪、登录、文件持久化或任何 3A 路线图验收。

## 本地完整日志 SHA-256（不附原件）

```text
e9a751ac638cc7e0b1272a5ce6c81bed79147ac700ff4f72d36ac0f319ff1106  setup.log
74033e2cb8620fa9bd3e151d07933e5aa3aeee892a61ad99d182807fbddac5fa  off.log
fab84b31abf800257c52e0d2d9afdea57f345191a345f82ac620fbcd76b66e5e  before-usage.log
3d0c81686c945dcb0e83e4e9e319019f3484c21afca663bdaca69fafdeb60f00  before-format.log
295fb6691a406c97ce712cbe8031f8407e0696f3c0a89f639db4ffe75185fa27  on.log
c44e5f779001396bc4c2370178e652fe9bf99ca20faeedfdf38fc9b008f3e36e  on-usage.log
ad1a8ce950d76e22f54829c9cb2262e0f08feb155e0116d506a1c27e4b681702  on-format.log
cad043b627c0dd387a3e73216c489bb21a044b5c67b73fe4d800f1849c3d7d9d  off2.log
512e28c65ed6221308ac6e996700ff065b2951605fbade5759c2d26fe97605b5  off2-format.log
0d26bb6c8037ea91cf3770c7e46c096e85045a53e9503ecf80ca68f4e5b30248  clean.log
729c2bc2ef003ce1870ceead777fb50b7a173818996c1998125c253963e4ca06  clean-format.log
cda62c734197219a14f4f765f64d6f73351d601493f32ae71c5ef5739806570f  docs.log
b026a75ac26f61019aef673b2ed067ee348b08a1b4e0587c6510ecf4e2d16780  guards.log
f1be57c7c5eabcb69723c25f2aa48c825116353a523f2932c6816d6726eeadcd  compare.log
on-usage.log 与 off2-usage.log、clean-usage.log 相同。
```

另在交付树独立执行同样固定版本、`TRACE=1` 的 `installed-root-tool installed-root-programs check`，5 个宿主程序、23 个 Python 用例通过，复建空模板 SHA-256 `371842a4fc634ed8e599d719db9aea4caa5676503524eb20596d639f80e8ece3`。构建完整日志 SHA-256 `e097823b69d9317d4ca055f0e15568570b7a976d03ff92184e283bc7ff2b2726`。独立重测两工具原名/别名各 8 个无输入命令，32/32 通过，日志 `174f859e43ddded36b608520eacc2d56135e1851bb455dd982ea455a831a515e`。不代表已正式封装或启动。
