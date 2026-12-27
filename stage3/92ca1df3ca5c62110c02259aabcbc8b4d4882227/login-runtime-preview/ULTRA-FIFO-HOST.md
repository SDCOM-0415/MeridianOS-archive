# 安装预览：登录映像借用与挂载读取的先后（仅宿主）

2026-12-27，Linux x86-64 隔离容器，Rust 1.85.1，Clang/LLVM 19.1.7，未使用虚拟化。关联主仓 92ca1df3ca5c62110c02259aabcbc8b4d4882227；下列均为独立预览树，**不是该主仓提交已包含的能力**。本记录不作实际启动、登录、时序改善或路线图验收结论。

## 对照与约束

- 有分段诊断：66cba572fa19e3261fb8862d59e431372a562842 → 69941e4c409d5edd23b6747d1e7c30d99108eafe。
- 无分段诊断：d4c7d16d9b27305cc3992f5f984e546689a318c5 → 0b3f87f19eca208d2fd8c5dedbc6ae93616aad94。
- 两组使用同一增量，SHA256 8f81f991987a00cff7dba8ab32e349ba014a8ecb95a61a17938e63f5b58149e0；git apply --cached --check、git diff --cached --check、git write-tree 均复核。仅改 installed_children.rs、installed_child_io.rs 和 installed-init.md。
- 仅已验证的登录创建请求，且其固定读取号仍对应同一挂载任务、同代、未答复的 184 B 普通读取，才把本轮唯一一次 FIFO 轮询放在借用映像前。释放账本保护后轮询，然后重查同一票据、父停泊和两项真实依赖。仍按最早流水出队，即便轮到较早设备请求，也不给挂载加轮。未命中仍先处理创建，保留空闲刷新。既有收尾窗口、VFS 释放及挂载提交检查、发送/停止、取时、截止、撤销和映像验证未修改。不会改变登录创建票据出现之前的处理顺序。

## 方法与结果

Rust 基础参数为 rustc --edition=2021 --cfg os_installed_init --cfg os_native_context --cfg os_native_gate --cfg os_service_tasks。宿主对隔离副本的 installed_child_io.rs 追加仅测试模块，编译入口 src/kernel/process.rs，加 --test -D warnings -C codegen-units=1 -C opt-level=2 -C overflow-checks=yes -C strip=symbols。依次用 --cfg os_installed_ready_trace --cfg os_installed_io_trace、仅 --cfg os_installed_ready_trace，以及均关闭。各项以独立进程 TRACE_MODE=N 运行 --test-threads=1 --nocapture。服务标识用固定合成摘要，测试时钟、调度器停泊、映射、授权源、存储与借用回调由夹具控制；真实借用入口只计数，随即返回失败，不加载或发布映像。夹具未执行设备 I/O、用户门或凭据流程，无来宾截图。

- Rust FIFO：0..27，双树改前、改后及改后关闭诊断五档各 **28/28**；两原树关键行一致，三候选关键行一致。执行实际 dispatch、exchange、spawn、demand、外层 poll、借用尝试、detach。更早设备控制请求由真实 dispatch 入队。在单个 184 B 观察剩一拍且借用模拟耗一拍时，原顺序为借用→父唤醒→挂载，读 TIMEOUT（status=11），未采样；候选先交付 184 B 后才借用。存在较早设备请求时，候选设备→借用→父唤醒→下一轮挂载，两次轮询各只服务一个请求。已过期仍未采样且 TIMEOUT；复核时到期仍 TIMEOUT；取消、VFS 归还失败、提交失败、代次或主体不符保留拒绝。轮询中父或设备依赖失效均不进入借用。无工作、无票据、已回复、其他角色、固定流水不符、四轮收尾上限、空闲刷新及两次逆序归还检查通过。额外负向选择字段检查包含在第 27 项。
- 旧收尾夹具：0..31，两个候选和关闭诊断各 **32/32**。
- Rust + C：Clang -std=c17 -Oz -Wall -Wextra -Werror -ffunction-sections -fdata-sections -DMRD_STORAGE_ELF=1 编译含 service.c 原 observe 的夹具、mountd.c、SDK bytes.c 和 start_data.c，宿主测试链接四个目标。双树改前、改后各 **12/12**。本组在读取入队时手动置入对应该读取的创建票据，真实 spawn 由上一组覆盖。原截止 200、当前 199、模拟借用耗一拍，原 C observe 返回 IO（7），候选在 199 已收取有效采样、STOP 轮询和最终取时，返回 CONTINUE（UINT32_MAX）；待下一轮才尝试借用。**存在更早的设备轮询、且它和借用恰好耗尽两拍时，两版仍为 IO**。已到期、采样后到期、停止、取消、投影不符、样本早于窗口、时钟回退、无借用、依赖撤销均维持预期。仅证明上述合成时序下的顺序差异，不能据此判定来宾超时由借用导致。
- UEFI 进程目标对象：基础参数加 --cfg os_installed_authority --cfg os_native_handles --cfg os_native_streams --cfg os_native_sessions --cfg os_installed_login_files --cfg os_installed_login --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=s -C no-vectorize-loops -C no-vectorize-slp --target x86_64-unknown-uefi -C no-redzone=yes；按上述诊断开关编译。两档前后 llvm-nm --undefined-only --demangle 无新增未定义符号。llvm-size 的 text 分别为 76825→78100、75011→76286 B，两档均增加 1275 B，数据及 BSS 不变。两候选关闭诊断后对象逐字节一致。不是整机映像容量或引导结果。

## 关键输出与完整日志 SHA256

    Rust 原树 case=0 order=451 status=11 bytes=0 samples=0 loans=1 passes=2 release=2
    Rust 候选 case=0 order=1453 status=0 bytes=184 samples=1 loans=1 passes=3 release=2
    Rust 候选 case=1 order=2451 status=10 bytes=0 samples=1 loans=1 passes=3 release=2
    C 原树 case=0 final_ticks=0 loans_at_return=1 rc=7 loans_after_poll=1
    C 候选 case=0 final_ticks=199 loans_at_return=0 rc=4294967295 loans_after_poll=1
    C 两版 case=1 final_ticks=0 loans_at_return=1 rc=7 loans_after_poll=1

order 数字依次表示 1 挂载、2 设备、3 空闲刷新、4 尝试借用、5 唤醒父；case=1 的 status=10 是设备零期限控制请求的 AGAIN，内层挂载返回 184 B。passes 含脱离后的空闲刷新，final_ticks=0 代表该次没有最终取时。

FIFO（分段改前、改后；无分段改前、改后；改后全关）：

    68acc89bbe256aca2cb7656a61528ee508d006f2a07840172e41d5247dd0e3c6  fifo-diagbase.log
    52edeb646bef915f141e3bb3dd3986223a962cade2fe3e5352d1ddeaace58b5a  fifo-diag.log
    da687178c10d7272e4a8dc652de499ce48689a4770439d437e63964ef4ae4f9b  fifo-origbase.log
    38386cf09e2cccffbb697bdbc9e4f348fa64d5a8c2a6003b5d9ceb12333c9e83  fifo-orig.log
    2ebdf2b7baa8bd37408530642a0dbfd739a51ec749bd8e1ce1b587f9b8486397  fifo-diagoff.log

旧收尾（分段、无分段、全关）：

    0702f2668f67d007f5fbc1ac641494ec52dbc87aaed718026c71abbb3fdc062c  tail-diag.log
    02210c09f197b7c9f8e612ef632ba5c2eaa0102b14614293f5433b6344663431  tail-orig.log
    02210c09f197b7c9f8e612ef632ba5c2eaa0102b14614293f5433b6344663431  tail-diagoff.log

C 对照（分段改前、改后；无分段改前、改后）：

    f7ef7465c64df873d16ccc696c31520d99e2b47d16a2e722284d45a6e066da0e  cross-diagbase.log
    68d16812ee067a0753a2bc60c12ceebc59cab9ce6df649e8d5a9178cfd5c8a81  cross-diag.log
    f7ef7465c64df873d16ccc696c31520d99e2b47d16a2e722284d45a6e066da0e  cross-origbase.log
    68d16812ee067a0753a2bc60c12ceebc59cab9ce6df649e8d5a9178cfd5c8a81  cross-orig.log

目标对象编译与检查：

    e7248fb5a55b8fb1d460ae1c13cad044abd054fbb81a5ee4903a5caaf516e354  build.out

夹具文件：

    d632b388a2dbeba22cb0c6336eabff48ccb66e0f8bcc759f540a7167b649a5e8  fifo-host.rs
    b9629681895194822523d413ad1214d81ec3f062f1ab4c71ba305a8d8ffd7591  tail-host.rs
    6cdbf4ec59f19c134204ba485c1a5e7abf17976573634a55bef9f11727a719e8  fifo-cross.rs
    f7613b156fdfa582b74dba47c94c3a0dee1f3992b217515153e555463baa75e4  fifo-service.c

早期夹具失败（不计入通过结果）：

    d5072a93aed234144116226a8f133b13d48b07a656a253dd6c0df9a47914cecf  tail-first.out
    cd829635aec1d870bf81025b6831bb0e417a4cd13e00760400591917c83c775a  fifo-first.log
    7a14619b062dd7ed4b6c597da67c47785c87e9e8055580a2a2dea85576f72395  fifo-second.log

初次多编译单元链接保留了未执行的映像发布分支，出现缺失宿主符号，改为单编译单元后重测。首版 FIFO 夹具误调用仅存储轮询，收尾次数为 4 而非 3，改调用真实外层轮询。第二版负向用例改写了已停泊任务号，与夹具唤醒契约冲突，改用同任务的不同主体做端到端拒绝检查，任务号不一致另做纯选择检查。均只修正夹具，候选源码未变。
