# 双盘 HOME 读侧：锁前核准与同址拒绝

- 对应主仓提交：`3227ef242379433d1a45e0c91405a7e87bf76f55`。
- 日期：2026-12-27 UTC。基线 a7e39a926e20d2e8501237f3bb14a2a7a35b1f57，单独候选树 9fdbc7b844fe2e8998504b9db0d98d051616ef52，补丁 SHA256 4a78cd9dfa0c650b4a6093cfe9909a187dfaba1627435d558f13d5c4fcb6a976。与写端树 1ffb4b4037fec012b8bc407375bb06997e063c62 合并试套，得到树 6ba4cf8fbddcb992c9f18933fa7cde45c0a096f8。此处所测仅为单独的读端候选及其基线，不把套用检查说成组合来宾验收。
- 隔离 x86_64 Linux 宿主，Rust 1.85.1、Clang 19。命令 bash read-qa/matrix；bash read-qa/boundary；python3 read-qa/docs.py。直接系统复核、启动槽、锁定账户、双源准入、文件重开五档；宿主 -Copt-level=2，独立 x86_64 UEFI 库 -Copt-level=s，均通过。源码与文档 git diff --cached --check 通过。docs/home.md 保留 31 个标题、65 个链接（36 个锚点）。
- 宿主只用内存内合成字段，锁和设备拥有者均为测试模型。测试窗口只复核持有状态，始终拒绝实际传输；实际介质入口误调即触发不可达陷阱。无媒体文件、不访问用户记录、不提供真实控制器、凭据或生产核准。不运行 QEMU。accepted=1 只表示进入测试窗口时持有状态检查为真，窗口仍返回失败，不向任何设备发读写或刷盘请求。
- 候选 100/100、基线 100/100 各符合预期；共 21 个对照路径发生收紧：此前除重开外的 4 档，各 4 个同对象时机（锁前、系统锁后、HOME 锁后、进入测试窗口）会继续通过核准比较，现均在相应比较处停止；5 档相同队列代次均从后段拦截提前到不取锁、不询问所有者。已取锁按 HOME、系统顺序释放，最后销毁一次性所有者。4 个同址时机、4 个拒绝时机、4 个字段失配时机、2 个锁失败、5 个静态几何和设备错误、1 个匹配控制，共 20 项/档。并非旧版本曾实际读盘或授权成功的证据。
- 另验证 8 种互斥组合均触发相应的显式 compile_error：系统复核与进程输出、启动授权、普通命令、单盘选择、HOME 回调、登录文件、存储代理混编，以及准入缺少启动槽。未注册真实所有者、未授权生产写入、未验证真实已保存文件、未重新启动，不作路线图勾选。

关键段：S/H 申请系统与 HOME 锁，h/s 释放 HOME 与系统锁，X 销毁一次性所有者。

    PASS alias-1 old=true queries=4 trace=SHhsX windows=1 accepted=1 io=0
    PASS alias-2 old=true queries=4 trace=SHhsX windows=1 accepted=1 io=0
    PASS alias-3 old=true queries=4 trace=SHhsX windows=1 accepted=1 io=0
    PASS alias-4 old=true queries=4 trace=SHhsX windows=1 accepted=1 io=0
    PASS same-generation old=true queries=4 trace=SHhsX windows=1 accepted=1 io=0
    PASS alias-1 old=false queries=1 trace=X windows=0 accepted=0 io=0
    PASS alias-2 old=false queries=2 trace=SsX windows=0 accepted=0 io=0
    PASS alias-3 old=false queries=3 trace=SHhsX windows=0 accepted=0 io=0
    PASS alias-4 old=false queries=4 trace=SHhsX windows=1 accepted=0 io=0
    PASS same-generation old=false queries=0 trace=X windows=0 accepted=0 io=0

日志 SHA256（不保存全量输出）：

    751daac421c7cf290ad1933a4778eb35a90d6e0f5fb50b970d3bcc6aad7f4798  boundary.log
    d6834a4cc8016bab6748125523a95cf6fbcb00f7c320efaea27bad4fb83a13d7  build-account.log
    d30400718fe4d70f2c47842438c44aa0afa617546abe3eb751b93989d6b08c39  build-admission.log
    fc39463bea14cde7810647eee800544d1bbd631e178020246fa21e0b31ef226f  build-owner.log
    dfb160c1f4b8fc24c35ab779ac92069683d9d2c4e58bfbbedf267233e7d82cea  build-plain.log
    e1032e418d0ba4dc3e75b6ac83c3f011fe37a4b84ba43992ef8af6d711ad8c63  build-reopen.log
    8631d9f23fabb8836942b986c1808a92105a25d58a0c1520a4dd0025a71aba38  check-base-account.log
    f929b426059b4171f511ad8551e73f129ea2c47f4729f909409c1d89566bf692  check-base-admission.log
    5a084239f0b7faac55074913be25bcd2342434a7de6aed1c5b769ddead3f3a46  check-base-owner.log
    2e74d1af05cb4701860a0523ff337b478e525d6e62e3e9ed19052ba8be16f1f2  check-base-plain.log
    ea2f83bd6cf1f11e556f677c41d1b50513832dbc8cf3dccea26435a2f9f915ed  check-base-reopen.log
    d8b3d13c4218cf5a805780f1a0ea645f703e54dcd7ff3927b013eef50c618b0c  check-read-side-account.log
    1cf5864d5923bed741acffc956e7f9a9d6a4f3a76ea110aee36614d86607824d  check-read-side-admission.log
    655cf0d0767fc0acc34cd3c10cdb2031062c32caa3f9ac4c2cde0af0eed6d17a  check-read-side-owner.log
    25dfe23dd886e4d00345e2ee1e822d8c9fd5884c0572c20ee1804372dce23308  check-read-side-plain.log
    6ac728c0fab41d34fc3808668492de916adc1188ecd51d9dc26fc130731e3391  check-read-side-reopen.log
    2c93442642513a263ca4f85bbc029cb61a791ee85df0198fec3ef42bc26e9150  docs.log
    25dfe23dd886e4d00345e2ee1e822d8c9fd5884c0572c20ee1804372dce23308  initial.log
    43022dd1ac089fb74edfca1709dcca98c09b41773466e25d39b5dd941151c0cc  matrix.log

## 最新主仓作为基线的独立复验

在 `36359fcd078d49e8928d8d68442836cf4e200f61` 干净检出上复放，产出与试套相同的 `6ba4cf8fbddcb992c9f18933fa7cde45c0a096f8`。独立重放五档宿主：基线各 20/20，候选各 20/20；UEFI 五档独立库与八组互斥配置拒绝通过。矩阵及边界输出与原组逐字节一致，分别为上文 `matrix.log` 和 `boundary.log` 摘要；不重复计数。此重放没有真实块设备、授权或实际读请求。

同配置 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check` 通过 5 个 C 宿主检查、23 个 Python 检查，默认的 early、EFI、Legacy 和 Virtio 测试盘四件二进制逐字节与前一提交相同。原始构建日志 SHA-256 `e716cccd395d94bf01b0da448b05c53855b932b94ed14127559b7bab3521a5ed`。不重复运行相同的默认维护镜像，无针对本改动的来宾运行或截图。批准的真实设备锁、文件读取与重启未验收。
