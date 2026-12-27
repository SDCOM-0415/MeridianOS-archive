# 双盘 HOME：设备侧驻留准入控制器（只读宿主检查）

- 对应主仓提交：`8450e0ced58c0c3f197a486443560a93c1d44486`。
- 2026-12-27（UTC+08）。主仓基线 `3227ef242379433d1a45e0c91405a7e87bf76f55`，单独候选树 `9a71860fe96ae1b699cea6aefe84f23277110470`，完整索引补丁 SHA-256 `3a4faa0d5212a97390c0f3647a15fb1f5c2c091538cee0dc403b986b60f7339d`。记录仅对应此树，不把后续合并或其他改动算作已测。
- 隔离 x86_64 Linux 临时目录，普通用户。Rust 1.85.1（宿主与 x86_64-unknown-uefi）、Clang/LLVM 19.1.7、Python 3.13.5、Git 2.47.3。宿主原生程序，无虚拟化、无 QEMU、无图形画面。
- 只用合成元数据和锁状态。执行主仓 `os_boot_pair_review_v1`、`Admission`、`Plan::bind`、`Controller`、`Bootstrap` 和 `Held`。测试库替代两份外部来源及驱动队列控制接口；读窗口只询问持锁状态，然后**无条件拒绝**。介质读取依赖均为不可达陷阱。没有实际审批、设备、凭据、磁盘 I/O、挂载或写端注册。

## 复现与结果

在基线干净副本用 `git apply --check --index`、`git apply --index` 应用候选，`git diff --cached --check` 无问题，`git write-tree` 与上述候选树相同。复现清单 `scripts.sha256` 的 SHA-256 为 `940ca2570903d1a9f2758d8df225e2173fad734acb85291e36ec4ea4ff1ca2d7`。宿主 `-Copt-level=2`、UEFI `-Copt-level=s`，均 `-Dwarnings -Cpanic=abort`。执行：

```sh
sha256sum -c scripts.sha256
bash run
# run 内部：bash read-qa/build read-side <档> <host 2|uefi s>
# bash controller/test <admission|reopen> <host 2|uefi s>
# bash controller/gate <admission|reopen> <host 2|uefi s>
# bash read-qa/boundary；python3 controller/docs.py
```

1. 双源准入 144/144，叠加账户和最后文件复核 146/146。各有 45 例进入检查窗口，其中 3 例连续三次保有两锁，42 例在窗口内第 1/2/3 次检查之一失效。另核对独立预案的领取顺序。逐阶段注入：缺源、同一对象、不同预案、设备代次错误、重新提供等值预案、撤销、过期、倒退、延长或缩短期限、占锁、拒锁、锁序号/路由/介质变更。失效后重复询问不能恢复；窗口退出之前不解锁，逆序释放已取得的锁，最后销毁保护源。重复入口均拒绝。
2. 原直接观察、启动槽、账户、准入、文件重开五档回归各 20/20，UEFI 五档独立库编译通过。原库 8 项互斥检查符合预期。新入口两档 × 两目标各 20 项拒绝试编符合预期，包括缺少任一库、混入写端/进程或 65 字节/32 字节对齐的守卫。每组合另比对无来源、旧所有者、旧准入三种入口：在“旧外部来源永远缺席”的编译夹具中，归一化对象路径和 Rust 符号散列后，指令及重定位与基线一致。主题文档 32 个标题、67 个链接及 36 个本地锚点检查通过。
3. 两档独立 UEFI 对象均无栈探测、panic、分配器或 memcmp 导入。额外用 65,536 字节的测试类型模拟大型常驻状态，64 字节、16 字节对齐的守卫恰在上限。只编译 UEFI 对象，`Pending::bind` 的局部栈调整量为 0x258 / 0x308；入口 0x8a8 / 0xa08，**不代表全调用链栈峰值**。命令 `bash controller/limits admission`、`bash controller/limits reopen`，独立脚本 SHA-256 `98cf8aa85c30f572d2d2eaf865f7383ec8122314f53d26d790e923a0bdcc8678`。

关键输出：A/E/D/C 为准入、部署领取、设备领取、确认，S/H 为锁请求，W 为拒绝读盘的检查窗口，h/s 为解锁，X 为销毁保护源，R 为撤销准入。held 只表示窗口内返回真的持锁次数。

```text
PASS control samples=11 events=AEDCSHWhsXR held=3 refusal=pair verification rejected io=0
PASS deny-home samples=7 events=AEDCSHsXR held=0 refusal=pair verification rejected io=0
PASS loss-9 samples=9 events=AEDCSHWhsXR held=0 refusal=pair verification rejected io=0
PASS home-serial-11 samples=11 events=AEDCSHWhsXR held=2 refusal=pair verification rejected io=0
```

## 失败、重验和边界

- 初次宿主夹具链接失败：`undefined reference to os_installed_sha256_v1`。补全不可达链接陷阱，未提供散列实现或假结果。日志 SHA-256 `80f205c960100f2f2979f08bae96d7ee00bd97c0fe638423cfa0bed5b11be614`。
- 第二次 `wrong-device` 夹具把 701 加一，意外与另一侧 702 重复，实际提前拒绝 `AEDXR` 而非预期 `AEDCXR`。更正注入值使之既错误又不重复，保留原重复值专测，未放宽产品判断。日志 SHA-256 `f09abfca9a6770a81ce9920778a38d35ec18b38102ebec90b09aeaed80dbb825`。
- 修正夹具后通过。随后把绑定结果直接写入驻留槽并收紧 BSP 入口契约。独立复测与全新副本重放均通过，不将重复运行累加。未接真实控制器、硬件排他或防回滚来源；未链接完整 PE、未运行双固件，不作为持久保存、登录或阶段验收。

### 日志摘要

`bash run` 输出（含各完整测试日志散列）SHA-256：`e00013dfa07e9b0d034bbfa944134459d196efb1f171a568a99c5e9f057b11a7`。不存原始日志、对象或中间文件。以下为复验各组及额外边界测试日志 SHA-256：

```text
d8b3d13c4218cf5a805780f1a0ea645f703e54dcd7ff3927b013eef50c618b0c  logs/base-account-host-2.log
d6834a4cc8016bab6748125523a95cf6fbcb00f7c320efaea27bad4fb83a13d7  logs/base-account-uefi-s.log
1cf5864d5923bed741acffc956e7f9a9d6a4f3a76ea110aee36614d86607824d  logs/base-admission-host-2.log
d30400718fe4d70f2c47842438c44aa0afa617546abe3eb751b93989d6b08c39  logs/base-admission-uefi-s.log
655cf0d0767fc0acc34cd3c10cdb2031062c32caa3f9ac4c2cde0af0eed6d17a  logs/base-owner-host-2.log
fc39463bea14cde7810647eee800544d1bbd631e178020246fa21e0b31ef226f  logs/base-owner-uefi-s.log
25dfe23dd886e4d00345e2ee1e822d8c9fd5884c0572c20ee1804372dce23308  logs/base-plain-host-2.log
dfb160c1f4b8fc24c35ab779ac92069683d9d2c4e58bfbbedf267233e7d82cea  logs/base-plain-uefi-s.log
6ac728c0fab41d34fc3808668492de916adc1188ecd51d9dc26fc130731e3391  logs/base-reopen-host-2.log
e1032e418d0ba4dc3e75b6ac83c3f011fe37a4b84ba43992ef8af6d711ad8c63  logs/base-reopen-uefi-s.log
751daac421c7cf290ad1933a4778eb35a90d6e0f5fb50b970d3bcc6aad7f4798  logs/boundary.log
d98a6f4baac30548c4472ade3485506cf4e3f05b0df02399a03e237be7d5de6b  logs/controller-admission-host-2.log
c6c367c35ddfb4d53c7117d0c7e938827b32c828d0fc544624de9e413d25f9f0  logs/controller-admission-uefi-s.log
4c670dc408367c6296a44866dddc61e80aac0a982ea7348d969dfcbf71dfa1b5  logs/controller-reopen-host-2.log
7757ed9dfc8c8e06b81a0cc42e14a26a82912f249486d5d01777412214e95ad8  logs/controller-reopen-uefi-s.log
644bf3f69855da0f5d03eedce56cf06ecdfe7ee1e2265bf2ba7944f5932f7943  logs/docs.log
3cbfbb29bd262e85294753977d94a1e179b2623f6e9188c3db2a3dc56583bf69  logs/gate-admission-host-2.log
0388de1d7aa233419986f96058f80e183be6bcb7b72c607f3c13d594a6f8524e  logs/gate-admission-uefi-s.log
3cbfbb29bd262e85294753977d94a1e179b2623f6e9188c3db2a3dc56583bf69  logs/gate-reopen-host-2.log
a1d6c4c63cf7ec2e90b79b02cc9c8ef127f735b242bc74f13fe7fbbe976170a5  logs/gate-reopen-uefi-s.log
44349f964c3bbde6cbf0e1ea23b36e606e58ac6f8fda29a9be5a25479099d7ec  results/limit1-admission.log
58316cec4102716d710c47756edb95f5555d11bbc84d878086b1644cf39d9367  results/limit1-reopen.log
```

## 最新主仓独立复验

从最新 `359051e311fac37ecedc0b65eacb7207e8d276da` 干净检出重放相同四路径变更，最终树 `76daff5aabf97ada799fd566425c213b25fb643c`。宿主重新执行两档控制器试验（144/144、146/146）、五档原入口和目标对象对照、互斥拒绝与两组额外栈边界。各份输出和上面的原日志摘要一致，重复不计作新的场景。边界夹具所有窗口都在读盘前拒绝，无有效设备来源、认证或物理排他。

默认 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check` 通过 5 个 C 宿主程序、23 个 Python 检查；early、EFI、Legacy 和 Virtio 测试盘逐字节等同已验证的默认基线。原始日志 SHA-256 `19e9e8c7686b4c02807fb57427ac48734f45c80bdc65692bbad38d71ddf6220e`。未重复运行相同的默认维护镜像。新增档只有宿主与 UEFI 独立对象证据；没有实际外部保护源与独立批准时不能完整连接此档，也不能做来宾验收，状态明确为未验证。
