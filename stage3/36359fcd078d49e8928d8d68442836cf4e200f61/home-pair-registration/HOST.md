# 双盘 HOME：登记交付、原挂载与暂存前核对

- 对应主仓提交：`36359fcd078d49e8928d8d68442836cf4e200f61`。
- 日期：2026-12-27 UTC。基线：a7e39a926e20d2e8501237f3bb14a2a7a35b1f57（树 22f86fdac2cfeb3d1f5d954035eddf36ff87b7ab）。候选树：1ffb4b4037fec012b8bc407375bb06997e063c62。补丁 SHA256 960ca27d4e7ed09ff4bbb0e23dd823fb822a7d30d64dedf44d574f5165914c10。
- 初测基线 a5ece7229277364488cd192d17f7727d487c9edb。a7e39a9 对 Rust 的修改仅是文档注释链接，候选已迁移并重新编译、测试。文档只更新 docs/home.md，31 个标题、65 个链接（36 个锚点）均核对，原引用未变。git diff --cached --check、干净基线 git apply --check 通过。
- 宿主：x86_64 Linux 非特权隔离容器；Rust 1.85.1，Clang/LLD 19，e2fsprogs 1.47.2、sfdisk 2.41.5。无 QEMU、无 KVM、无真实身份或核准、无块设备、无挂载。临时普通测试文件独占；临时卷仅为此次测试生成。
- 重放：bash qa/make-libs；bash qa/procbuild；bash qa/build host src 2；bash qa/link src 2；python3 qa/check.py qa/host-src-2/driver；bash qa/reallink src 2；bash qa/build uefi src 2；python3 qa/docs.py。O2 为 -Copt-level=2。正式命令 make installed-home-pair-libs PROCESS_TASKS=1 SERVICE_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 EXT4_PROBE=1 INSTALLED_AUTHORITY=1 INSTALLED_COMMAND=1 INSTALLED_OUTPUT=1，通过。宿主及 UEFI 的双盘回调、单盘回调、双盘不带回调三档均可编译。

## O2 结论与关键段

- 回调表测试和真实进程账本登记测试分开，合计 122 项符合预期。纯策略 78、文件介质 33、真实进程账本仅登记 11。对照树的差异是复现历史缺口，不代表旧树满足收紧后的边界。
- 测试表故障注入：同对象、同队列代次拒绝；交付期间 8 例（提前 offer/stage/abort、嵌套登记、停用、存储失效、策略失效、同对象）从旧版返回成功改为拒绝、并且旧表不可继续取得输出权；6 种错误挂载/视图在询问授权方前被拒。保留前撤销、过期、任务失效不触碰介质。不保证独立第三方批准实际存在。
- 单独静态链接原 src/kernel/process.rs 和 installed_output.rs，使用从源码重建的 6 个程序摘要。调度和登记时机使用测试替身，未参与的设备/登录依赖设为不可到达陷阱。正常登记 1、既有表/无任务/无守卫/不可停车/窗口关闭/非监督者 6 项拒绝。登记返回瞬间发生失效、策略退役、地址别名、显式停用的 4 项拒绝且只收回一次。该组不触发登录、回调或磁盘事务。
- 介质组使用模拟授权和设备、真实 Rust 回调与 ext4 事务：2 个 32 MiB 合成 GPT 文件盘，24 MiB 日志卷，系统对象只读。新建 29、委派子输出追加 17、覆盖 17 次 4096 字节写，共 63 写和 27 次 fsync；离线重开两个卷 e2fsck -fn 通过，debugfs 核对 1000:1000、0600、单链接及确切字节。系统盘与 HOME 分区外散列不变。拒绝 22 项均无写入（其中 2 项有预刷）；8 项未确认事务隔离，使用可丢弃副本、不声称回滚。系统盘无写入和刷盘。
- 未覆盖：真实控制器独立占有、部署授权与防回滚、普通登录、来宾进程输出、跨重启、独立 SavedPin 复核或硬件刷盘。正式部署仍为单只读盘；未把观察结果转成写权限。不是阶段验收。

## 迭代中的失败

1. 初版在 expire-in-reserve 上出现一次不该尝试的控制保留，未访问介质。补充授权返回后复核后修正。
2. 初版宿主程序构建找不到 x86_64-unknown-none 的 core（E0463），改用已有匹配 sysroot。初版真实账本试链缺 8 个不可达外部符号，补充宿主专用不可达陷阱；未改动生产代码，调用即终止，不返回成功。
3. 对照 retire-at-return 原断言把旧登记函数成功等同于未收回，实际旧版返回 true、控制方已 retire=1。记录为旧树缺口，修正对照断言，候选要求返回 false 且只收回一次。

关键段：

    PASS nested-offer during old=false registered=false offers=0 reserves=0 pins=0 retired=1 reads=[0, 0] writes=0 sync=0
    PASS bad-view gate old=false registered=true offers=0 reserves=0 pins=0 retired=1 reads=[0, 0] writes=0 sync=0
    PASS create published old=false registered=true offers=1 reserves=1 pins=1 retired=1 reads=[582, 773] writes=29 sync=9
    PASS append published old=false registered=true offers=1 reserves=1 pins=1 retired=1 reads=[582, 734] writes=17 sync=9
    PASS replace published old=false registered=true offers=1 reserves=1 pins=1 retired=1 reads=[582, 734] writes=17 sync=9
    PASS TOTAL 111 {'invalid': 26, 'different': 2, 'missing': 2, 'lost': 1, 'rejected': 1, 'during': 8, 'gate': 38, 'published': 3, 'denied': 22, 'isolated': 8}
    PASS real-process normal old=false registration=true retire=1 callbacks=0 media=0
    PASS real-process retire-at-return old=false registration=false retire=1 callbacks=0 media=0

原始日志 SHA256（不收录全量日志或中间产物）：

    ca7070570c3d8dac871be75c62e1cd32efc5c8814ad832c85095e053792572b3  official.log
    272e35f227213ec8e6dcd37094214a51d1cee33d0e570efad735f43fa6a2084a  rebuild-proc.log
    fb9451fa8ea850271dadb9ce21e27624c93a92cda6058fee19bc2004cb40f690  check-src-2.log
    6a350efc999a61c8ee09386997d62055b3b2145137d3e531d2c7ddff43ffc348  real-src-2.log
    2c93442642513a263ca4f85bbc029cb61a791ee85df0198fec3ef42bc26e9150  docs.log
    7364c27d677f6a3dec29525af18b2616a74606b742b098e34a4bfab519811cf6  first.log
    6ad8403dd28ad51cc8ccf25d9f75608684ddb27403f5141976d7a0b4ad076397  procbuild.log
    4efac1bc5c13c5be16be0fc3fcbcb53434780c3466e8bfac4f8e4510284188d8  real1.log
    ca01c8c4afb1c5c519db0c5fc8fb0a7e6fb7e271b98eef8772ab5875675af990  first-matrix.log
    6796c040b7753d495fa843e9746263589a21294c6418647dbc3a63e816b63f6e  real-base0.log

## 主代理独立复验

从最新主仓提交重新检出并应用上述三路径差异，索引树精确复现。重新运行 O2 合成盘与真实账本登记，111/111 + 11/11，日志摘要与宿主作者结果一致；与原测试重叠，不相加。正式双盘库链接通过。原版和候选分别以 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check` 构建，5 个 C 宿主检查和 23 个 Python 检查通过。默认 EFI、Legacy 启动镜像、早期镜像和受控测试盘四份二进制逐字节相同；没有重复运行只会覆盖同一字节的默认 QEMU，未执行本功能的来宾路径，也没有截图。

```text
28e82755c711a7dc57756662554714c2a432819a08c0ac749b25033136be485c  EFI
6ed0a838d27d088c74dc6b91feec3491d60c3fed4157c638f8d79a52401f7c11  BIOS
0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32  early.img
df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597  virtio-test.img
8f9f699783986a9831661d71396ddc7d27e0d7f92e8f598a1ad08125e33cfa2d  root-default-log
e841d3aae78e3714c223a44002570b459349604c502c2af1984248b7c3989ea0  root-home-pair-link-log
bb2f40556ecae96715a31ad4a9ab6e01eaa0caede75643984e524718d716bc9e  root-process-ledger-build-log
```
